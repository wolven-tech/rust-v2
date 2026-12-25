//! `rv2-isa compose --check`: every routed page mounts a prebuilt screen or
//! block (006, "Composition is enforced, not suggested").
//!
//! None of the eight bets before this check mounted a single rv2-kit or
//! rv2-affect screen, block or component in a product page, and nothing
//! noticed. An index agents may consult was not enough; this makes the
//! absence a gate failure.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

use crate::index::{Component, Fallible};
use crate::library::{Library, Search};
use crate::product::{Fid, Product, Target};
use crate::ratchet::{self, Entry, RATCHET};
use crate::repo::{self, FOUNDATION, GATE_CONTRACT, Identity};
use crate::routes::{self, Route};
use crate::screens;
use crate::tree::{Fs, Tree};

/// The most raw elements a page the ratchet does not list may hold.
pub const NEW_PAGE_RAW_LIMIT: usize = 40;
/// The most raw elements an `auth-callback` waiver admits.
pub const AUTH_CALLBACK_RAW_LIMIT: usize = 10;
/// Gallery groups whose roots are prebuilt.
pub const PREBUILT_GROUPS: &[&str] = &["Screens", "Blocks"];
pub const WAIVER_KINDS: &[&str] = &["not-found", "auth-callback", "legal", "gallery"];

/// A Library component that is the root of a `Screens` or `Blocks` module.
/// A part never counts on its own.
pub fn is_prebuilt(c: &Component) -> bool {
    c.root.is_none()
        && c.group
            .as_deref()
            .is_some_and(|g| PREBUILT_GROUPS.contains(&g))
}

/// A control a `legal` page may not carry: a button, input or form.
pub fn is_interactive(name: &str) -> bool {
    let words = pascal_words(name);
    words
        .iter()
        .any(|w| matches!(w.as_str(), "button" | "input" | "form"))
        || crate::isa::replacements("button").contains(&name)
        || crate::isa::replacements("input").contains(&name)
}

fn pascal_words(name: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    for c in name.chars() {
        if c.is_uppercase() && !word.is_empty() {
            words.push(std::mem::take(&mut word));
        }
        word.push(c.to_ascii_lowercase());
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
}

/// One routed page, measured.
#[derive(Debug, Clone)]
pub struct Page {
    pub app: String,
    pub route: Route,
    /// Product components the page reaches, chrome and layouts removed.
    pub closure: Vec<Fid>,
    /// Prebuilt roots named by the page or a component it names directly.
    pub mounted: Vec<String>,
    /// Raw element names across the closure.
    pub raw: Vec<String>,
    /// Every Library key the closure names.
    pub library: BTreeSet<String>,
    pub doc: String,
}

#[derive(Debug, Clone)]
pub struct AppPages {
    pub dir: String,
    pub pages: Vec<Page>,
    pub no_router: bool,
}

/// Every app's pages in `tree`.
pub fn analyse(tree: &dyn Tree, library: &Library) -> Fallible<Vec<AppPages>> {
    let product = Product::read(tree)?;
    let mut out = Vec::new();
    for app in &product.apps {
        let routes = routes::of(tree, &product, library, app);
        out.push(measure(&product, library, &app.dir, routes));
    }
    Ok(out)
}

fn measure(product: &Product, library: &Library, dir: &str, routes: routes::Routes) -> AppPages {
    let children = |fid: &Fid| -> Vec<Fid> {
        product
            .targets(library, fid)
            .into_iter()
            .filter_map(|t| match t {
                Target::Product(f) => Some(f),
                Target::Library(_) => None,
            })
            .collect()
    };
    let reach = |from: &Fid, stop: &BTreeSet<Fid>| -> Vec<Fid> {
        let mut seen = vec![from.clone()];
        let mut queue = vec![from.clone()];
        while let Some(at) = queue.pop() {
            for next in children(&at) {
                if !stop.contains(&next) && !seen.contains(&next) {
                    seen.push(next.clone());
                    queue.push(next);
                }
            }
        }
        seen
    };
    let layouts: BTreeSet<Fid> = routes.layouts.iter().cloned().collect();
    let page_fids: Vec<&Fid> = routes.pages.iter().filter_map(|r| r.fid.as_ref()).collect();
    let mut reached: BTreeMap<Fid, usize> = BTreeMap::new();
    for fid in &page_fids {
        for f in reach(fid, &layouts) {
            *reached.entry(f).or_default() += 1;
        }
    }
    // Reached by at least two pages and by at least half of them: a shared
    // shell, which cannot satisfy the gate for every page.
    let chrome: BTreeSet<Fid> = reached
        .into_iter()
        .filter(|(_, n)| *n >= 2 && n * 2 >= page_fids.len())
        .map(|(f, _)| f)
        .collect();
    let mut pages = Vec::new();
    for route in routes.pages {
        let mut page = Page {
            app: dir.to_string(),
            route,
            closure: Vec::new(),
            mounted: Vec::new(),
            raw: Vec::new(),
            library: BTreeSet::new(),
            doc: String::new(),
        };
        if let Some(fid) = page.route.fid.clone() {
            let mut stop: BTreeSet<Fid> = chrome.union(&layouts).cloned().collect();
            stop.remove(&fid);
            page.closure = reach(&fid, &stop);
            page.doc = product.doc(&fid);
            let direct: Vec<Fid> = std::iter::once(fid.clone())
                .chain(children(&fid).into_iter().filter(|f| !stop.contains(f)))
                .collect();
            for f in &page.closure {
                page.raw.extend(product.raw_elements(f));
                for t in product.targets(library, f) {
                    if let Target::Library(key) = t {
                        let prebuilt = library.component(&key).is_some_and(is_prebuilt);
                        if prebuilt && direct.contains(f) && !page.mounted.contains(&key) {
                            page.mounted.push(key.clone());
                        }
                        page.library.insert(key);
                    }
                }
            }
        }
        pages.push(page);
    }
    AppPages {
        dir: dir.to_string(),
        pages,
        no_router: routes.no_router,
    }
}

/// A gate failure: where, what, and what to compose instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub app: String,
    pub route: String,
    pub page: String,
    pub condition: String,
    pub candidates: Vec<String>,
}

impl Finding {
    fn repo(condition: impl Into<String>) -> Self {
        Self {
            app: String::new(),
            route: String::new(),
            page: String::new(),
            condition: condition.into(),
            candidates: Vec::new(),
        }
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.app.is_empty() {
            return write!(f, "{}", self.condition);
        }
        write!(
            f,
            "apps/{} {} ({}): {}",
            self.app, self.route, self.page, self.condition
        )?;
        if !self.candidates.is_empty() {
            write!(f, "\n    candidates: {}", self.candidates.join(", "))?;
        }
        Ok(())
    }
}

/// The top three prebuilt roots for the page's doc sentence, route segments
/// and component name.
pub fn candidates(library: &Library, page: &Page) -> Vec<String> {
    let segments: Vec<&str> = page
        .route
        .path
        .split('/')
        .filter(|s| !s.is_empty() && !s.starts_with(':'))
        .collect();
    let name = page.route.component.rsplit("::").next().unwrap_or_default();
    let query = format!(
        "{} {} {}",
        page.doc,
        segments.join(" "),
        pascal_words(name).join(" ")
    );
    let how = Search {
        flat: true,
        ..Search::default()
    };
    library
        .search(&query, how)
        .into_iter()
        .filter(|h| is_prebuilt(h.component))
        .take(3)
        .map(|h| h.component.key.clone())
        .collect()
}

/// Why the page's waiver does not hold, or `None` when it does.
pub fn waiver_problem(page: &Page, identity: Identity) -> Option<String> {
    let waiver = page.route.waiver.as_ref()?;
    let path = page.route.path.as_str();
    let fails = |why: &str| Some(format!("waiver `{}` does not hold: {why}", waiver.kind));
    match waiver.kind.as_str() {
        "not-found" if page.route.catch_all() => None,
        "not-found" => fails("the route is not the enum's catch-all (`/:..segments`)"),
        "auth-callback" => {
            let last = path
                .split('/')
                .rfind(|s| !s.is_empty() && !s.starts_with(':'))
                .unwrap_or_default();
            if !matches!(last, "callback" | "oauth" | "verify") {
                fails("the path's last static segment is not callback, oauth or verify")
            } else if page.raw.len() > AUTH_CALLBACK_RAW_LIMIT {
                fails(&format!(
                    "{} raw elements, more than {AUTH_CALLBACK_RAW_LIMIT}",
                    page.raw.len()
                ))
            } else {
                None
            }
        }
        "legal" => {
            let at_legal_path =
                matches!(path, "/terms" | "/privacy" | "/cookies") || path.starts_with("/legal/");
            let controls: Vec<&str> = page
                .library
                .iter()
                .map(|k| k.rsplit("::").next().unwrap_or_default())
                .filter(|n| is_interactive(n))
                .chain(
                    page.raw
                        .iter()
                        .map(String::as_str)
                        .filter(|r| matches!(*r, "form" | "button" | "input")),
                )
                .collect();
            if !at_legal_path {
                fails("the path is not /terms, /privacy, /cookies or under /legal/")
            } else if !controls.is_empty() {
                fails(&format!("the page mounts {}", controls.join(", ")))
            } else {
                None
            }
        }
        "gallery" if identity == Identity::RustV2 && page.app == "web" => None,
        "gallery" => fails("only rust-v2's own apps/web may carry a gallery"),
        other => Some(format!(
            "unknown waiver kind `{other}`; the kinds are {}",
            WAIVER_KINDS.join(", ")
        )),
    }
}

/// The composition conditions `page` breaks, given its ratchet limit.
pub fn conditions(page: &Page, listed: Option<usize>, identity: Identity) -> Vec<String> {
    if page.route.waiver.is_some() {
        return waiver_problem(page, identity).into_iter().collect();
    }
    let Some(_) = page.route.fid else {
        return vec![format!(
            "`{}` is not a component in the product sources",
            page.route.component
        )];
    };
    let mut out = Vec::new();
    if listed.is_none() && page.mounted.is_empty() {
        out.push(
            "mounts no prebuilt screen or block in its own body or a component it names directly"
                .to_string(),
        );
    }
    let limit = listed.unwrap_or(NEW_PAGE_RAW_LIMIT);
    if page.raw.len() > limit {
        out.push(format!(
            "{} raw elements, over its limit of {limit}{}",
            page.raw.len(),
            if listed.is_some() {
                " in the ratchet"
            } else {
                ""
            }
        ));
    }
    out
}

/// What `compose --check` printed and found.
#[derive(Debug, Default)]
pub struct Outcome {
    pub findings: Vec<Finding>,
    pub notes: Vec<String>,
    pub pages: usize,
}

/// The repo-level conditions shared by `--check` and `--write-ratchet`.
fn foundation_finding(root: &Path, identity: Identity) -> Option<Finding> {
    if identity == Identity::RustV2 {
        return None;
    }
    let problem = match std::fs::read_to_string(root.join(FOUNDATION)) {
        Err(_) => format!("{FOUNDATION} is missing; a fork must carry it"),
        Ok(text) => match repo::parse_foundation(&text) {
            Ok(_) => return None,
            Err(e) => format!("{FOUNDATION} is unparsable: {e}"),
        },
    };
    Some(Finding::repo(problem))
}

/// A fork whose ratchet never existed and whose base `foundation.toml`
/// predates [`GATE_CONTRACT`] may bootstrap. Otherwise `Err` says why not.
pub fn may_bootstrap(root: &Path, identity: Identity) -> Result<(), String> {
    bootstrap_rule(root, identity, |_| repo::ever_existed(root, RATCHET))
}

/// What `--check` asks before a working-tree ratchet the base lacks may set
/// limits: [`may_bootstrap`], except that only history reachable from the
/// base counts. The adoption PR commits the file it bootstrapped, so `--all`
/// history would refuse that PR's own push.
fn may_keep_bootstrap(root: &Path, identity: Identity) -> Result<(), String> {
    bootstrap_rule(root, identity, |base| repo::existed_at(root, base, RATCHET))
}

fn bootstrap_rule(
    root: &Path,
    identity: Identity,
    existed: impl FnOnce(&str) -> bool,
) -> Result<(), String> {
    if identity == Identity::RustV2 {
        return Err("rust-v2 ships its ratchet empty; it never bootstraps".into());
    }
    if let Some(f) = foundation_finding(root, identity) {
        return Err(f.condition);
    }
    let base = repo::base(root)?;
    if existed(&base) {
        return Err(format!(
            "{RATCHET} exists in this repository's history; restore it"
        ));
    }
    if let Some(text) = repo::show(root, &base, FOUNDATION) {
        let version = repo::parse_foundation(&text)
            .map_err(|e| format!("{FOUNDATION} at {base} is unparsable: {e}"))?
            .contract_version
            .unwrap_or(0);
        if version >= GATE_CONTRACT {
            return Err(format!(
                "{FOUNDATION} at the base {base} has contract_version {version}; \
                 a fork made at contract {GATE_CONTRACT} or later starts with the gate"
            ));
        }
    }
    Ok(())
}

/// `rv2-isa compose --check` over the working tree at `root`.
pub fn check(root: &Path, library: &Library, identity: Identity) -> Fallible<Outcome> {
    let mut out = Outcome::default();
    out.findings.extend(foundation_finding(root, identity));
    let apps = analyse(&Fs::new(root), library)?;
    if apps.is_empty() {
        return Ok(out);
    }
    let work = std::fs::read_to_string(root.join(RATCHET)).ok();
    let limits = match repo::base(root) {
        Ok(base) => ratchet::limits(
            repo::show(root, &base, RATCHET).as_deref(),
            work.as_deref(),
            &base,
            || may_keep_bootstrap(root, identity),
        ),
        Err(e) => {
            out.findings.push(Finding::repo(format!(
                "no base to compare {RATCHET} against: {e}"
            )));
            ratchet::limits(None, work.as_deref(), "working tree", || {
                Err("there is no base".into())
            })
        }
    };
    if limits.missing {
        out.findings
            .push(Finding::repo(match may_bootstrap(root, identity) {
                Ok(()) => format!(
                    "{RATCHET} is missing; this fork predates the gate, so run \
                 `rv2-isa compose --write-ratchet` and commit it"
                ),
                Err(_) => format!(
                    "{RATCHET} is missing; restore the template's empty file (a header, no entries)"
                ),
            }));
    }
    out.findings
        .extend(limits.findings.iter().cloned().map(Finding::repo));
    out.notes.extend(limits.notes.iter().cloned());
    match std::fs::read_to_string(root.join(screens::SCREENS)) {
        Err(_) => out.findings.push(Finding::repo(format!(
            "{} is missing; a repository with a routed app must list its pages there",
            screens::SCREENS
        ))),
        Ok(text) => match screens::rows(&text) {
            Ok(rows) => out.findings.extend(screens::check_agreement(
                &rows,
                library,
                &apps,
                &limits.listed,
            )),
            Err(e) => out.findings.push(Finding::repo(e)),
        },
    }
    for app in &apps {
        if app.no_router {
            out.findings.push(Finding {
                app: app.dir.clone(),
                route: String::new(),
                page: String::new(),
                condition: "no router: no Routable enum and no dioxus::launch call".into(),
                candidates: Vec::new(),
            });
        }
        for page in &app.pages {
            out.pages += 1;
            let listed = limits
                .listed
                .get(&(page.app.clone(), page.route.path.clone()))
                .copied();
            for condition in conditions(page, listed, identity) {
                out.findings.push(Finding {
                    app: page.app.clone(),
                    route: page.route.path.clone(),
                    page: page.route.component.clone(),
                    condition,
                    candidates: candidates(library, page),
                });
            }
        }
    }
    Ok(out)
}

/// The entries `--write-ratchet` records: every page failing today.
pub fn failing(apps: &[AppPages], identity: Identity) -> Vec<Entry> {
    apps.iter()
        .flat_map(|a| &a.pages)
        .filter(|p| !conditions(p, None, identity).is_empty())
        .map(|p| Entry {
            app: p.app.clone(),
            route: p.route.path.clone(),
            raw: p.raw.len(),
        })
        .collect()
}

/// `rv2-isa compose --write-ratchet`: write the bootstrap ratchet, refusing
/// unless [`may_bootstrap`] allows it.
pub fn write_ratchet(root: &Path, library: &Library, identity: Identity) -> Fallible<Vec<Entry>> {
    may_bootstrap(root, identity).map_err(|e| format!("--write-ratchet refused: {e}"))?;
    let apps = analyse(&Fs::new(root), library)?;
    let entries = failing(&apps, identity);
    let path = root.join(RATCHET);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, ratchet::render(&entries))?;
    Ok(entries)
}
