//! The library: every UI crate an rv2 product composes from, ranked by tier
//! (`docs/architecture/006-rv2-shadcn-and-library-index.md`).
//!
//! [`Index`] stays the `rv2-ui` instruction set with its own semantics;
//! `Library` wraps it and adds `rv2-kit`, `rv2-shadcn` and `rv2-affect`, read
//! from each crate's public surface. `kit-index.*` is written from the first,
//! `library-index.json` and `library/<crate>.md` from the rest.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::equivalents::{self, EQUIVALENTS, Equivalents, Row, UNMAPPED_RATCHET};
use crate::gallery::{self, Entry};
use crate::graph::{self, GRAPH, Graph};
use crate::index::{self, Component, Fallible, Index, Mode, TypeDoc};
use crate::surface::{Surface, pascal};

pub const LIBRARY_JSON: &str = "docs/design-system/library-index.json";
pub const LIBRARY_DIR: &str = "docs/design-system/library";
pub const UNDOCUMENTED_RATCHET: &str = "tooling/isa/undocumented-ratchet.txt";
/// Above any word score, so `find button` answers `Button` first.
pub const EXACT_ROOT_BONUS: usize = 1000;

/// A crate the library reads besides `rv2-ui`, in tier order.
pub struct Crate {
    pub name: &'static str,
    pub tier: u8,
    pub src: &'static str,
    /// `Strict` fails without it. `rv2-shadcn` is required only once its
    /// `lib.rs` exists, so the index builds while the crate is being ported.
    pub required: bool,
}

pub const CRATES: &[Crate] = &[
    Crate {
        name: "rv2-kit",
        tier: 2,
        src: "crates/rv2-kit/src",
        required: true,
    },
    Crate {
        name: "rv2-shadcn",
        tier: 3,
        src: "crates/rv2-shadcn/src",
        required: false,
    },
    Crate {
        name: "rv2-affect",
        tier: 4,
        src: "crates/rv2-affect/src",
        required: true,
    },
];

/// A crate whose public components must all carry a doc comment.
const FULLY_DOCUMENTED: &str = "rv2-shadcn";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Library {
    /// `rv2-ui`, today's semantics.
    pub kit: Index,
    /// `rv2-kit`, `rv2-shadcn`, `rv2-affect`.
    pub others: Vec<Component>,
    /// The other crates' operands, with `crate_name`.
    pub types: Vec<TypeDoc>,
    pub equivalents: Vec<Row>,
    pub graph: Graph,
}

/// What `library-index.json` holds.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
struct LibraryFile {
    components: Vec<Component>,
    types: Vec<TypeDoc>,
    #[serde(default)]
    equivalents: Vec<Row>,
}

/// How `Library::search` narrows and groups.
#[derive(Debug, Clone, Copy, Default)]
pub struct Search<'a> {
    /// Only this crate's components.
    pub krate: Option<&'a str>,
    /// One line per component, no equivalents grouping.
    pub flat: bool,
    /// Include the motion showcases (UI9).
    pub all: bool,
}

/// One answer: the component to use and, for a grouped row, the other
/// members in tier order.
#[derive(Debug)]
pub struct Hit<'a> {
    pub component: &'a Component,
    pub alternatives: Vec<&'a Component>,
    pub score: usize,
}

impl Library {
    /// Build from the sources under `root`, `rv2-ui` first.
    pub fn build(root: &Path, mode: Mode) -> Fallible<Self> {
        let kit = index::build(root, mode)?;
        let entries = match std::fs::read_to_string(root.join(gallery::REGISTRY)) {
            Ok(source) => {
                gallery::entries(&source).map_err(|e| format!("{}: {e}", gallery::REGISTRY))?
            }
            Err(_) if mode == Mode::Lenient => Vec::new(),
            Err(e) => return Err(format!("{}: {e}", gallery::REGISTRY).into()),
        };
        let mut others = Vec::new();
        let mut types = Vec::new();
        for krate in CRATES {
            let src = root.join(krate.src);
            if !src.join("lib.rs").is_file() {
                if mode == Mode::Strict && krate.required {
                    return Err(format!("{}/lib.rs: not found", krate.src).into());
                }
                continue;
            }
            read_crate(root, krate, &entries, &mut others, &mut types)?;
        }
        let mut library = Self {
            kit,
            others,
            types,
            equivalents: Vec::new(),
            graph: Graph::default(),
        };
        let table = match std::fs::read_to_string(root.join(EQUIVALENTS)) {
            Ok(text) => Some(text),
            Err(_) if mode == Mode::Lenient => None,
            Err(e) => return Err(format!("{EQUIVALENTS}: {e}").into()),
        };
        if let Some(table) = table {
            let all: Vec<&Component> = library.components().collect();
            library.equivalents = Equivalents::parse(&table, &all, &library.kit.intents, mode)?;
        }
        library.link_alternatives();
        library.graph = graph::build(root, &library)?;
        if mode == Mode::Strict {
            let bare: Vec<String> = library
                .others
                .iter()
                .filter(|c| c.crate_name == FULLY_DOCUMENTED && c.docs.is_empty())
                .map(|c| format!("`{}` has no doc comment", c.key))
                .collect();
            if !bare.is_empty() {
                return Err(format!(
                    "every {FULLY_DOCUMENTED} component needs a `///` doc comment whose first \
                     sentence is its intent:\n  {}",
                    bare.join("\n  ")
                )
                .into());
            }
        }
        Ok(library)
    }

    /// The index files as committed, for a binary run outside a workspace.
    pub fn from_json(kit: &str, library: &str, graph: &str) -> Fallible<Self> {
        let file: LibraryFile = serde_json::from_str(library)?;
        Ok(Self {
            kit: Index::from_json(kit)?,
            others: file.components,
            types: file.types,
            equivalents: file.equivalents,
            graph: Graph::from_json(graph)?,
        })
    }

    pub fn to_json(&self) -> String {
        let file = LibraryFile {
            components: self.others.clone(),
            types: self.types.clone(),
            equivalents: self.equivalents.clone(),
        };
        let mut json = serde_json::to_string_pretty(&file).expect("the library serializes");
        json.push('\n');
        json
    }

    /// Each row member's alternatives: the row's other keys, in tier order.
    fn link_alternatives(&mut self) {
        let rows = self.equivalents.clone();
        let link = |c: &mut Component| {
            c.alternatives.clear();
            for row in rows.iter().filter(|r| r.keys().any(|k| *k == c.key)) {
                for key in row.keys() {
                    if *key != c.key && !c.alternatives.contains(key) {
                        c.alternatives.push(key.clone());
                    }
                }
            }
        };
        self.kit.components.iter_mut().for_each(link);
        self.others.iter_mut().for_each(link);
    }

    /// The component `query` names: a key, `<crate>::<Name>`, or a bare
    /// name, which picks the lowest tier.
    pub fn pick(&self, query: &str) -> Option<&Component> {
        if let Some(c) = self.component(query) {
            return Some(c);
        }
        if let Some((krate, name)) = query.split_once("::")
            && !name.contains("::")
        {
            return self.named(name).into_iter().find(|c| c.crate_name == krate);
        }
        self.named(query).into_iter().next()
    }

    /// The components that are parts of `root_key`.
    pub fn parts(&self, root_key: &str) -> Vec<&Component> {
        self.components()
            .filter(|c| c.root.as_deref() == Some(root_key))
            .collect()
    }

    /// Components ranked against `query` across every crate (006, "Search").
    ///
    /// Each component is scored as `Index::search` scores it, plus
    /// [`EXACT_ROOT_BONUS`] for a root the query names exactly. Every
    /// equivalents row with a positively scored member becomes one group
    /// scored by its best member, a part scoring for its root's row at half
    /// its score, so `InputGroupButton` cannot lift `TextField`'s row above
    /// `Button`. Groups and ungrouped components sort by score, ties by tier,
    /// and a group answers with its lowest-tier member.
    pub fn search(&self, query: &str, how: Search<'_>) -> Vec<Hit<'_>> {
        let words = index::query_words(query);
        if words.is_empty() {
            return Vec::new();
        }
        let wanted = |c: &Component| {
            how.krate.is_none_or(|k| c.crate_name == k) && (how.all || !is_motion(c))
        };
        let named = query.split_whitespace().collect::<String>();
        let scored: Vec<(usize, &Component)> = self
            .components()
            .filter(|c| wanted(c))
            .map(|c| {
                let mut score = index::score(&words, c);
                if c.root.is_none() && c.name.eq_ignore_ascii_case(&named) {
                    score += EXACT_ROOT_BONUS;
                } else if c.root.is_some() && !how.flat {
                    score = score.div_ceil(2);
                }
                (score, c)
            })
            .filter(|(score, _)| *score > 0)
            .collect();
        let rank = |a: &Hit<'_>, b: &Hit<'_>| {
            b.score
                .cmp(&a.score)
                .then(a.component.tier.cmp(&b.component.tier))
                .then_with(|| a.component.key.cmp(&b.component.key))
        };
        if how.flat {
            let mut hits: Vec<Hit<'_>> = scored
                .into_iter()
                .map(|(score, component)| Hit {
                    component,
                    alternatives: Vec::new(),
                    score,
                })
                .collect();
            hits.sort_by(rank);
            return hits;
        }
        let root_key = |c: &Component| c.root.clone().unwrap_or_else(|| c.key.clone());
        let mut hits = Vec::new();
        let mut grouped = std::collections::HashSet::new();
        for row in &self.equivalents {
            let best = scored
                .iter()
                .filter(|(_, c)| row.keys().any(|k| *k == root_key(c)))
                .map(|(score, _)| *score)
                .max();
            let Some(score) = best else {
                continue;
            };
            let mut members: Vec<&Component> = row
                .keys()
                .filter_map(|k| self.component(k))
                .filter(|c| wanted(c))
                .collect();
            members.sort_by_key(|c| c.tier);
            for (_, c) in &scored {
                if row.keys().any(|k| *k == root_key(c)) {
                    grouped.insert(c.key.clone());
                }
            }
            let mut members = members.into_iter();
            if let Some(component) = members.next() {
                hits.push(Hit {
                    component,
                    alternatives: members.collect(),
                    score,
                });
            }
        }
        for (score, component) in scored {
            if !grouped.contains(&component.key) {
                hits.push(Hit {
                    component,
                    alternatives: Vec::new(),
                    score,
                });
            }
        }
        hits.sort_by(rank);
        let mut seen = std::collections::HashSet::new();
        hits.retain(|h| seen.insert(h.component.key.clone()));
        hits
    }

    /// Per crate, the roots no equivalents row names.
    pub fn unmapped(&self) -> BTreeMap<String, Vec<&Component>> {
        equivalents::unmapped(self.components(), &self.equivalents)
    }

    /// Every component, `rv2-ui` first, then by tier.
    pub fn components(&self) -> impl Iterator<Item = &Component> {
        self.kit.components.iter().chain(&self.others)
    }

    /// The component with this key.
    pub fn component(&self, key: &str) -> Option<&Component> {
        self.components().find(|c| c.key == key)
    }

    /// Every component with this bare name, lowest tier first.
    pub fn named(&self, name: &str) -> Vec<&Component> {
        let mut found: Vec<&Component> = self
            .components()
            .filter(|c| c.name.eq_ignore_ascii_case(name))
            .collect();
        found.sort_by_key(|c| c.tier);
        found
    }

    /// Public components with no doc comment, per crate.
    pub fn undocumented(&self) -> BTreeMap<String, usize> {
        let mut counts = BTreeMap::new();
        for krate in CRATES {
            let count = self
                .others
                .iter()
                .filter(|c| c.crate_name == krate.name && c.docs.is_empty())
                .count();
            if self.others.iter().any(|c| c.crate_name == krate.name) {
                counts.insert(krate.name.to_string(), count);
            }
        }
        counts
    }

    /// The crate's own page, `library/<crate>.md`.
    pub fn crate_markdown(&self, krate: &str) -> String {
        let mut out = String::new();
        let _ = write!(
            out,
            "# {krate} component index\n\n\
             Generated by `rv2-isa index --write`; do not edit. `cargo xtask ci` fails when\n\
             this file differs from what the generator writes. Its sources are\n\
             `crates/{krate}/src`, walked from `lib.rs`, and the gallery registry in\n\
             `crates/rv2-gallery/src/registry.rs`. The same data is in\n\
             [`../library-index.json`](../library-index.json); decisions in\n\
             [`../../architecture/006-rv2-shadcn-and-library-index.md`](../../architecture/006-rv2-shadcn-and-library-index.md).\n"
        );
        let mine: Vec<&Component> = self
            .others
            .iter()
            .filter(|c| c.crate_name == krate)
            .collect();
        let unmapped = self.unmapped();
        let unmapped = unmapped.get(krate).map(Vec::as_slice).unwrap_or_default();
        let _ = write!(
            out,
            "\n## Unmapped roots\n\n{} root(s) appear in no row of \
             [`../equivalents.md`](../equivalents.md); `tooling/isa/unmapped-ratchet.txt` \
             holds the count, which may only fall.\n\n",
            unmapped.len()
        );
        for c in unmapped {
            let _ = writeln!(out, "- `{}`", c.key);
        }
        let mut groups: BTreeMap<String, Vec<&Component>> = BTreeMap::new();
        for c in &mine {
            groups.entry(group_of(c)).or_default().push(c);
        }
        for (group, members) in &groups {
            let _ = write!(out, "\n## {group}\n");
            for c in members {
                out.push('\n');
                out.push_str(&marked(index::component_markdown(c, 3), c));
            }
        }
        out
    }
}

/// `markdown` with ` · prebuilt` closing its key line when `c` is a
/// screen or block root, the kind the composition gate counts.
fn marked(mut markdown: String, c: &Component) -> String {
    if crate::compose::is_prebuilt(c)
        && let Some(end) = markdown.match_indices('\n').nth(2).map(|(i, _)| i)
    {
        markdown.insert_str(end, " · prebuilt");
    }
    markdown
}

/// A motion showcase (UI9): `rv2-ui`'s `motion` module, or a module under
/// another crate's `motion`.
pub fn is_motion(c: &Component) -> bool {
    if c.crate_name == index::KIT_CRATE {
        !c.in_isa
    } else {
        c.module.split("::").next() == Some("motion")
    }
}

/// The `Cargo.toml` line a bet adds to use `krate`.
pub fn dependency_line(krate: &str) -> String {
    format!(
        "{krate} = {{ git = \"https://github.com/wolven-tech/rust-v2\", package = \"{krate}\" }}"
    )
}

/// The theme component a page renders once before using `krate`.
pub fn theme_for(krate: &str) -> Option<&'static str> {
    match krate {
        "rv2-kit" | "rv2-affect" => Some("rv2_affect::Rv2Theme"),
        "rv2-shadcn" => Some("rv2_shadcn::ShadcnTheme"),
        _ => None,
    }
}

/// The class rule `show` prints for a crate whose styling is prefixed.
pub fn class_rule(krate: &str) -> Option<&'static str> {
    (krate == "rv2-shadcn").then_some(
        "app code passes unprefixed layout classes in `class` and never writes `sh:`; \
         the variants are props",
    )
}

/// What `show` adds after the component itself: where it comes from, what
/// to add and render to use it, its preview, its parts and its alternatives.
pub fn usage(library: &Library, c: &Component) -> String {
    let mut out = String::from("## Use it\n\n");
    let _ = writeln!(out, "- crate `{}`, tier {}", c.crate_name, c.tier);
    let _ = writeln!(out, "- key `{}`", c.key);
    let _ = writeln!(
        out,
        "- prebuilt: {}",
        if crate::compose::is_prebuilt(c) {
            "yes, a screen or block a page mounts whole"
        } else {
            "no"
        }
    );
    let _ = writeln!(out, "- `use {};`", c.path);
    let _ = writeln!(out, "- `Cargo.toml`: `{}`", dependency_line(&c.crate_name));
    match theme_for(&c.crate_name) {
        Some(theme) => {
            let _ = writeln!(out, "- render `{theme}` once, at the app root");
        }
        None => {
            out.push_str("- no theme component: rv2-ui styles come from the app's Tailwind build\n")
        }
    }
    if let Some(rule) = class_rule(&c.crate_name) {
        let _ = writeln!(out, "- class rule: {rule}");
    }
    if let Some(slug) = &c.slug {
        let _ = writeln!(
            out,
            "- gallery: `/components/{slug}` on the rv2 site (`apps/web`)"
        );
    }
    if let Some(spec) = &c.spec {
        let _ = writeln!(out, "- spec: `{spec}`");
    }
    if let Some(root) = &c.root {
        let _ = writeln!(out, "- part of `{root}`");
    }
    let parts = library.parts(&c.key);
    if !parts.is_empty() {
        let names: Vec<String> = parts.iter().map(|p| format!("`{}`", p.name)).collect();
        let _ = writeln!(out, "- parts: {}", names.join(", "));
    }
    if !c.alternatives.is_empty() {
        let mut alternatives: Vec<&Component> = c
            .alternatives
            .iter()
            .filter_map(|k| library.component(k))
            .collect();
        alternatives.sort_by_key(|a| a.tier);
        let keys: Vec<String> = alternatives
            .iter()
            .map(|a| format!("`{}`", a.key))
            .collect();
        let _ = writeln!(out, "- alternatives: {}", keys.join(", "));
    }
    out
}

/// The sidebar group, or the top-level module for an item the gallery does
/// not list.
pub fn group_of(c: &Component) -> String {
    c.group.clone().unwrap_or_else(|| {
        let top = c.module.split("::").next().unwrap_or_default();
        pascal(if top.is_empty() { "crate" } else { top })
    })
}

fn read_crate(
    root: &Path,
    krate: &Crate,
    entries: &[Entry],
    others: &mut Vec<Component>,
    all_types: &mut Vec<TypeDoc>,
) -> Fallible<()> {
    let surface = Surface::read(&root.join(krate.src))?;
    let rust = krate.name.replace('-', "_");
    let mut components = Vec::new();
    let mut types = Vec::new();
    for (at, items) in surface.public_modules() {
        let module = surface.modules[at].segments.join("::");
        index::read_items(&module, &items, &mut components, &mut types);
    }
    for c in &mut components {
        let at = if c.module.is_empty() {
            String::new()
        } else {
            format!("::{}", c.module)
        };
        c.crate_name = krate.name.to_string();
        c.tier = krate.tier;
        c.in_isa = false;
        c.key = format!("{}{at}::{}", krate.name, c.name);
        c.path = format!("{rust}{at}::{}", c.name);
    }
    assign_roots(&mut components);
    for c in &mut components {
        let module_path = if c.module.is_empty() {
            rust.clone()
        } else {
            format!("{rust}::{}", c.module)
        };
        let root_name = c
            .root
            .as_deref()
            .and_then(|k| k.rsplit_once("::"))
            .map(|(_, n)| n.to_string());
        let in_module = || entries.iter().filter(|e| e.module_path == module_path);
        let own = in_module().find(|e| e.name == c.name);
        let entry = own
            .or_else(|| in_module().find(|e| Some(&e.name) == root_name.as_ref()))
            .or_else(|| in_module().next());
        if let Some(entry) = entry {
            c.group = Some(entry.group.clone());
            c.slug = Some(entry.slug.clone());
            c.spec = entry.spec.clone();
        }
        // The first doc sentence is the intent; without one, the spec's title
        // or the gallery's name for the entry that previews it.
        c.intent = Some(first_sentence(&c.docs))
            .filter(|s| !s.is_empty())
            .or_else(|| {
                let own = entry?;
                own.spec
                    .as_deref()
                    .and_then(|spec| spec_title(&root.join(spec)))
                    .or_else(|| Some(own.name.clone()))
            });
    }
    for ty in &mut types {
        ty.crate_name = krate.name.to_string();
    }
    components.sort_by(|a, b| {
        (&a.module, a.root.is_some(), &a.name).cmp(&(&b.module, b.root.is_some(), &b.name))
    });
    types.sort_by(|a, b| (&a.module, &a.name).cmp(&(&b.module, &b.name)));
    others.extend(components);
    all_types.extend(types);
    Ok(())
}

/// A module's root is the component named for it (`dialog` → `Dialog`); its
/// other components are parts and point at the root's key. A module with no
/// such component treats every component as a root.
pub fn assign_roots(components: &mut [Component]) {
    let roots: BTreeMap<(String, String), String> = components
        .iter()
        .filter(|c| {
            let last = c.module.rsplit("::").next().unwrap_or_default();
            !last.is_empty() && c.name == pascal(last)
        })
        .map(|c| ((c.crate_name.clone(), c.module.clone()), c.key.clone()))
        .collect();
    for c in components.iter_mut() {
        c.root = roots
            .get(&(c.crate_name.clone(), c.module.clone()))
            .filter(|key| **key != c.key)
            .cloned();
    }
}

/// The first sentence of a doc comment's first paragraph.
pub fn first_sentence(docs: &str) -> String {
    let line = index::first_line(docs);
    match line.find(". ") {
        Some(end) => line[..=end].to_string(),
        None => line,
    }
}

fn spec_title(path: &Path) -> Option<String> {
    std::fs::read_to_string(path)
        .ok()?
        .lines()
        .find_map(|l| l.strip_prefix("# "))
        .map(|t| t.trim().to_string())
}

/// One `crate count` pair per line; `#` starts a comment.
pub fn parse_ratchet(text: &str) -> BTreeMap<String, usize> {
    text.lines()
        .map(|line| line.split('#').next().unwrap_or("").trim())
        .filter(|line| !line.is_empty())
        .filter_map(|line| {
            let (name, count) = line.rsplit_once(char::is_whitespace)?;
            Some((name.trim().to_string(), count.parse().ok()?))
        })
        .collect()
}

/// Every way the measured counts disagree with a ratchet. A count above its
/// line fails, and so does one below it: the line is lowered in the same
/// change, so the gain cannot be spent again.
pub fn judge(
    what: &str,
    file: &str,
    counts: &BTreeMap<String, usize>,
    ratchet: &BTreeMap<String, usize>,
) -> Vec<String> {
    let mut problems = Vec::new();
    for (name, &count) in counts {
        let allowed = ratchet.get(name).copied().unwrap_or(0);
        if count > allowed {
            problems.push(format!(
                "{name}: {count} {what}, {allowed} allowed by {file}"
            ));
        } else if count < allowed {
            problems.push(format!(
                "{name}: {count} {what} now, {allowed} on {file}; lower its line"
            ));
        }
    }
    for (name, &allowed) in ratchet {
        if !counts.contains_key(name) && allowed > 0 {
            problems.push(format!(
                "{name}: not indexed, {allowed} on {file}; remove its line"
            ));
        }
    }
    problems
}

/// Every crate whose count rose above its line in the merge-base copy. A
/// crate the base copy has no line for is being introduced, and the
/// working-tree line is its limit.
pub fn above_base(
    what: &str,
    file: &str,
    counts: &BTreeMap<String, usize>,
    base: &BTreeMap<String, usize>,
    rev: &str,
) -> Vec<String> {
    counts
        .iter()
        .filter_map(|(name, &count)| {
            let limit = *base.get(name)?;
            (count > limit).then(|| {
                format!(
                    "{name}: {count} {what}, {limit} on {file} at the merge-base {rev}; \
                     the line only falls"
                )
            })
        })
        .collect()
}

/// The ratchet problems for the library under `root`: the working-tree
/// files must equal the measured counts, and no count may rise above the
/// merge-base copy, so raising a line with its count does not pass. With no
/// base copy, the working-tree file is the limit.
pub fn ratchet_problems(root: &Path, library: &Library) -> Vec<String> {
    let read =
        |file: &str| parse_ratchet(&std::fs::read_to_string(root.join(file)).unwrap_or_default());
    let base = crate::repo::base(root).ok();
    let base_copy = |file: &str| {
        let rev = base.as_deref()?;
        crate::repo::show(root, rev, file).map(|text| (rev, parse_ratchet(&text)))
    };
    let unmapped: BTreeMap<String, usize> = library
        .unmapped()
        .into_iter()
        .map(|(krate, roots)| (krate, roots.len()))
        .collect();
    let mut problems = Vec::new();
    for (what, file, counts) in [
        (
            "public component(s) without a doc comment",
            UNDOCUMENTED_RATCHET,
            library.undocumented(),
        ),
        ("root(s) in no equivalents row", UNMAPPED_RATCHET, unmapped),
    ] {
        problems.extend(judge(what, file, &counts, &read(file)));
        if let Some((rev, limits)) = base_copy(file) {
            problems.extend(above_base(what, file, &counts, &limits, rev));
        }
    }
    problems
}

/// The files `sync` owns, each with its content.
fn outputs(library: &Library) -> Vec<(String, String)> {
    let mut files = vec![
        (index::MARKDOWN.to_string(), library.kit.to_markdown()),
        (index::JSON.to_string(), library.kit.to_json()),
        (LIBRARY_JSON.to_string(), library.to_json()),
        (GRAPH.to_string(), library.graph.to_json()),
    ];
    for krate in CRATES {
        if library.others.iter().any(|c| c.crate_name == krate.name) {
            files.push((
                format!("{LIBRARY_DIR}/{}.md", krate.name),
                library.crate_markdown(krate.name),
            ));
        }
    }
    files
}

/// Regenerate every index file under `root` and report which differ from
/// what is committed. Writes when `write` is set, and then also removes a
/// crate page no crate produces any more.
pub fn sync(root: &Path, write: bool) -> Fallible<Vec<String>> {
    if !root.join(index::KIT_SRC).join("lib.rs").is_file() {
        return Err(format!(
            "{} is not an rv2 workspace: {}/lib.rs is missing",
            root.display(),
            index::KIT_SRC
        )
        .into());
    }
    let library = Library::build(root, Mode::Strict)?;
    let files = outputs(&library);
    let mut stale = Vec::new();
    for (path, content) in &files {
        let target = root.join(path);
        if std::fs::read_to_string(&target).ok().as_deref() != Some(content.as_str()) {
            stale.push(path.clone());
            if write {
                if let Some(dir) = target.parent() {
                    std::fs::create_dir_all(dir)?;
                }
                std::fs::write(&target, content)?;
            }
        }
    }
    if let Ok(pages) = std::fs::read_dir(root.join(LIBRARY_DIR)) {
        for page in pages {
            let page = page?.path();
            let Some(name) = page.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let path = format!("{LIBRARY_DIR}/{name}");
            if name.ends_with(".md") && !files.iter().any(|(p, _)| *p == path) {
                stale.push(path);
                if write {
                    std::fs::remove_file(&page)?;
                }
            }
        }
    }
    Ok(stale)
}

/// The gate: fail when a committed index file is not what the sources
/// produce, or a ratchet moved.
pub fn check(root: &Path) -> Fallible<()> {
    let stale = sync(root, false)?;
    if !stale.is_empty() {
        return Err(format!(
            "stale component index: {}\n         run `cargo run -p rv2-isa -- index --write` and commit the result",
            stale.join(", ")
        )
        .into());
    }
    let library = Library::build(root, Mode::Strict)?;
    let problems = ratchet_problems(root, &library);
    if !problems.is_empty() {
        return Err(format!(
            "a library ratchet moved\n         {}",
            problems.join("\n         ")
        )
        .into());
    }
    println!("component index matches the kit");
    Ok(())
}
