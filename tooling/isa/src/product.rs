//! Product sources (006, "Composition is enforced, not suggested", "Terms"):
//! every workspace member that is not a foundation crate, read as one tree,
//! with each component a page names resolved to a product component or a
//! Library key.

use std::collections::BTreeSet;
use std::path::Path;

use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;

use crate::graph;
use crate::index::{self, Fallible};
use crate::library::Library;
use crate::surface::Surface;
use crate::tree::Tree;

/// rust-v2's own `crates/*` and `tooling/*` members, at the commit this
/// binary was built from. In a fork a vendored copy of one of these is still
/// foundation, so a screen added to it there is not prebuilt; anything else is
/// product, whatever it is called.
pub const FOUNDATION_CRATES: &[&str] = &[
    "crates/rv2-a2ui",
    "crates/rv2-a2ui-dioxus",
    "crates/rv2-affect",
    "crates/rv2-ai",
    "crates/rv2-allsource",
    "crates/rv2-analytics",
    "crates/rv2-api-types",
    "crates/rv2-client",
    "crates/rv2-domain",
    "crates/rv2-events",
    "crates/rv2-gallery",
    "crates/rv2-jobs",
    "crates/rv2-kit",
    "crates/rv2-shadcn",
    "crates/rv2-shared",
    "crates/rv2-ui",
    "tooling/isa",
    "tooling/xtask",
];

/// The `members` of the root `Cargo.toml`, with `dir/*` expanded.
pub fn members(tree: &dyn Tree) -> Fallible<Vec<String>> {
    let text = tree
        .read(Path::new("Cargo.toml"))
        .ok_or("Cargo.toml: not found")?;
    let start = text
        .find("members")
        .and_then(|at| text[at..].find('[').map(|open| at + open + 1))
        .ok_or("Cargo.toml: no [workspace] members")?;
    let end = text[start..]
        .find(']')
        .map(|close| start + close)
        .ok_or("Cargo.toml: unterminated members")?;
    let mut out = Vec::new();
    for line in text[start..end].lines() {
        let line = line.split('#').next().unwrap_or_default();
        for quoted in line.split(',') {
            let member = quoted.trim().trim_matches('"');
            if member.is_empty() {
                continue;
            }
            match member.strip_suffix("/*") {
                Some(dir) => out.extend(
                    tree.dirs(Path::new(dir))
                        .into_iter()
                        .map(|d| format!("{dir}/{d}"))
                        .filter(|d| tree.is_file(&Path::new(d).join("Cargo.toml"))),
                ),
                None => out.push(member.to_string()),
            }
        }
    }
    Ok(out)
}

/// What the gate needs from a member's `Cargo.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Manifest {
    pub package: String,
    pub lib_name: Option<String>,
    pub depends_on_dioxus: bool,
}

pub fn manifest(text: &str) -> Manifest {
    let mut out = Manifest::default();
    let mut table = String::new();
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            table = line.trim_matches(['[', ']']).to_string();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let (key, value) = (key.trim(), value.trim().trim_matches('"'));
        match table.as_str() {
            "package" if key == "name" => out.package = value.to_string(),
            "lib" if key == "name" => out.lib_name = Some(value.to_string()),
            "dependencies" if key == "dioxus" || key.starts_with("dioxus.") => {
                out.depends_on_dioxus = true;
            }
            _ => {}
        }
    }
    out
}

/// One crate root of the product: a library or an app's `main.rs`.
pub struct CrateSrc {
    /// The member directory, `apps/web` or `crates/rv2-hiring`.
    pub dir: String,
    /// The name other crates write in a path, `rv2_hiring`.
    pub ident: String,
    pub bin: bool,
    pub surface: Surface,
}

/// A component fn: crate, module and name.
pub type Fid = (usize, usize, String);

/// What a path in a component body names.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Target {
    Product(Fid),
    Library(String),
}

/// An app: a member under `apps/` that depends on dioxus.
pub struct App {
    /// `web`, `app`, `hiring`.
    pub dir: String,
    /// Its crate roots, the library first.
    pub crates: Vec<usize>,
}

pub struct Product {
    pub crates: Vec<CrateSrc>,
    pub apps: Vec<App>,
}

impl Product {
    /// Read every non-foundation member from `tree`.
    pub fn read(tree: &dyn Tree) -> Fallible<Self> {
        let mut crates = Vec::new();
        let mut apps = Vec::new();
        for member in members(tree)? {
            if FOUNDATION_CRATES.contains(&member.as_str()) {
                continue;
            }
            let Some(text) = tree.read(&Path::new(&member).join("Cargo.toml")) else {
                continue;
            };
            let manifest = manifest(&text);
            let src = Path::new(&member).join("src");
            let app = member
                .strip_prefix("apps/")
                .filter(|_| manifest.depends_on_dioxus);
            let mut roots = Vec::new();
            let lib_ident = manifest
                .lib_name
                .clone()
                .unwrap_or_else(|| manifest.package.clone())
                .replace('-', "_");
            for (file, bin) in [("lib.rs", false), ("main.rs", true)] {
                if !tree.is_file(&src.join(file)) || (bin && app.is_none()) {
                    continue;
                }
                let surface = Surface::read_crate(tree, &src, file)?;
                roots.push(crates.len());
                crates.push(CrateSrc {
                    dir: member.clone(),
                    ident: lib_ident.clone(),
                    bin,
                    surface,
                });
            }
            if let Some(dir) = app {
                apps.push(App {
                    dir: dir.to_string(),
                    crates: roots,
                });
            }
        }
        Ok(Self { crates, apps })
    }

    /// The component fn `fid` names.
    pub fn function(&self, fid: &Fid) -> Option<&syn::ItemFn> {
        let (c, m, name) = fid;
        self.crates[*c].surface.modules[*m]
            .items
            .iter()
            .find_map(|item| match item {
                syn::Item::Fn(f) if is_component(f) && f.sig.ident == name => Some(f),
                _ => None,
            })
    }

    /// What `path`, written in module `m` of crate `c`, names.
    pub fn resolve(
        &self,
        library: &Library,
        c: usize,
        m: usize,
        path: &[String],
    ) -> Option<Target> {
        self.resolve_at(library, c, m, path, 0)
    }

    fn resolve_at(
        &self,
        library: &Library,
        c: usize,
        m: usize,
        path: &[String],
        depth: usize,
    ) -> Option<Target> {
        if depth > 16 {
            return None;
        }
        let surface = &self.crates[c].surface;
        let first = path.first()?;
        let here = || surface.modules[m].segments.clone();
        match first.as_str() {
            "crate" => return self.lookup(library, c, &path[1..], depth),
            "self" => {
                let mut abs = here();
                abs.extend(path[1..].iter().cloned());
                return self.lookup(library, c, &abs, depth);
            }
            "super" => {
                let abs = surface.absolute(m, path)?;
                return self.lookup(library, c, &abs, depth);
            }
            _ => {}
        }
        if surface.child(m, first).is_some() {
            let mut abs = here();
            abs.extend(path.iter().cloned());
            return self.lookup(library, c, &abs, depth);
        }
        let (names, globs) = surface.uses(m);
        if let Some((_, to)) = names.iter().find(|(alias, _)| alias == first) {
            let full: Vec<String> = to.iter().chain(&path[1..]).cloned().collect();
            if full.as_slice() != path {
                return self.resolve_at(library, c, m, &full, depth + 1);
            }
        }
        if path.len() == 1 {
            if self.defines(c, m, first) {
                return Some(Target::Product((c, m, first.clone())));
            }
            return globs.iter().find_map(|glob| {
                let mut full = glob.clone();
                full.push(first.clone());
                self.resolve_at(library, c, m, &full, depth + 1)
            });
        }
        self.external(library, c, first, &path[1..], depth)
    }

    /// A path from the root of crate `c`.
    fn lookup(&self, library: &Library, c: usize, abs: &[String], depth: usize) -> Option<Target> {
        let (name, modules) = abs.split_last()?;
        let m = self.crates[c].surface.module_at(modules)?;
        if self.defines(c, m, name) {
            return Some(Target::Product((c, m, name.clone())));
        }
        self.resolve_at(library, c, m, std::slice::from_ref(name), depth + 1)
            .filter(|t| *t != Target::Product((c, m, name.clone())))
    }

    /// A path whose first segment names another crate.
    fn external(
        &self,
        library: &Library,
        from: usize,
        krate: &str,
        rest: &[String],
        depth: usize,
    ) -> Option<Target> {
        let product = self
            .crates
            .iter()
            .enumerate()
            .filter(|(i, k)| k.ident == krate && *i != from && !k.bin)
            .map(|(i, _)| i)
            .next();
        if let Some(c) = product {
            return self.lookup(library, c, rest, depth + 1);
        }
        library_key(library, &krate.replace('_', "-"), rest).map(Target::Library)
    }

    fn defines(&self, c: usize, m: usize, name: &str) -> bool {
        self.function(&(c, m, name.to_string())).is_some()
    }

    /// Every component the body of `fid` names, product or Library.
    pub fn targets(&self, library: &Library, fid: &Fid) -> BTreeSet<Target> {
        let Some(f) = self.function(fid) else {
            return BTreeSet::new();
        };
        let mut paths = Vec::new();
        graph::paths_in(f.block.to_token_stream(), &mut paths);
        paths
            .iter()
            .filter(|p| p.last().is_some_and(|n| n.starts_with(char::is_uppercase)))
            .filter_map(|p| self.resolve(library, fid.0, fid.1, p))
            .filter(|t| *t != Target::Product(fid.clone()))
            .collect()
    }

    /// The raw elements in the `rsx!` invocations of `fid`'s body, by name.
    pub fn raw_elements(&self, fid: &Fid) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(f) = self.function(fid) {
            raw_elements(f.block.to_token_stream(), false, &mut out);
        }
        out
    }

    /// The first doc sentence of `fid`, or nothing.
    pub fn doc(&self, fid: &Fid) -> String {
        self.function(fid)
            .map(|f| crate::library::first_sentence(&doc_text(&f.attrs)))
            .unwrap_or_default()
    }
}

fn doc_text(attrs: &[syn::Attribute]) -> String {
    let mut out = Vec::new();
    for attr in attrs.iter().filter(|a| a.path().is_ident("doc")) {
        if let syn::Meta::NameValue(nv) = &attr.meta
            && let syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(s),
                ..
            }) = &nv.value
        {
            out.push(s.value().trim().to_string());
        }
    }
    out.join("\n")
}

/// A `#[component]` fn, or an `UpperCamel` fn returning `Element`.
pub fn is_component(f: &syn::ItemFn) -> bool {
    if index::has_attr(&f.attrs, "component") {
        return true;
    }
    let returns_element = match &f.sig.output {
        syn::ReturnType::Type(_, ty) => ty
            .to_token_stream()
            .into_iter()
            .last()
            .is_some_and(|t| t.to_string() == "Element"),
        syn::ReturnType::Default => false,
    };
    returns_element && f.sig.ident.to_string().starts_with(char::is_uppercase)
}

/// The Library key `rv2_<crate>::<rest…>` names: the component at that
/// module, else the one root of that name in the crate.
pub fn library_key(library: &Library, krate: &str, rest: &[String]) -> Option<String> {
    let (name, modules) = rest.split_last()?;
    let module = modules.join("::");
    let named: Vec<_> = library
        .components()
        .filter(|c| c.crate_name == krate && c.name == *name)
        .collect();
    if let Some(exact) = named.iter().find(|c| c.module == module) {
        return Some(exact.key.clone());
    }
    let roots: Vec<_> = named.iter().copied().filter(|c| c.root.is_none()).collect();
    match (named.as_slice(), roots.as_slice()) {
        ([one], _) | (_, [one]) => Some(one.key.clone()),
        _ => None,
    }
}

/// Words that open an expression in RSX rather than an element: `if a {`,
/// `for x in xs {`, `match m {`. The brace that follows one is a body.
const EXPRESSION_KEYWORDS: &[&str] = &["if", "for", "match", "while", "loop", "else"];

/// Every raw element in `tokens`: inside an `rsx!` invocation, a lowercase
/// identifier followed by a brace group. Comments and string literals are not
/// tokens, so they cannot match.
pub fn raw_elements(tokens: TokenStream, in_rsx: bool, out: &mut Vec<String>) {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    let mut i = 0;
    // After `if`, `for`, `match`… everything up to the body's brace is an
    // expression, and the body is RSX again.
    let mut expression = false;
    while i < tokens.len() {
        match &tokens[i] {
            TokenTree::Ident(ident) => {
                let name = ident.to_string();
                let next = tokens.get(i + 1);
                if name == "rsx"
                    && let (Some(TokenTree::Punct(bang)), Some(TokenTree::Group(group))) =
                        (next, tokens.get(i + 2))
                    && bang.as_char() == '!'
                {
                    raw_elements(group.stream(), true, out);
                    i += 3;
                    continue;
                }
                if EXPRESSION_KEYWORDS.contains(&name.as_str()) {
                    expression = in_rsx;
                } else if in_rsx
                    && !expression
                    && is_lowercase_ident(&name)
                    && let Some(TokenTree::Group(group)) = next
                    && group.delimiter() == proc_macro2::Delimiter::Brace
                {
                    out.push(name.trim_start_matches("r#").to_string());
                }
            }
            TokenTree::Group(group) => {
                let body = expression && group.delimiter() == proc_macro2::Delimiter::Brace;
                if body {
                    expression = false;
                }
                raw_elements(group.stream(), in_rsx && (body || !expression), out);
            }
            TokenTree::Punct(_) | TokenTree::Literal(_) => {}
        }
        i += 1;
    }
}

fn is_lowercase_ident(name: &str) -> bool {
    let name = name.trim_start_matches("r#");
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !matches!(name, "move" | "async" | "unsafe" | "in" | "let" | "mut")
}
