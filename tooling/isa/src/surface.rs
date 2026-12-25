//! A crate's public surface, walked from `lib.rs` (006, "Identity").
//!
//! A component is keyed at the module an importer names: the `pub mod` that
//! defines it, or the public module that `pub use`s it out of a private one
//! (`mod view; pub use view::*;`). A component reachable by neither route is
//! not on the surface, so every indexed path imports. `rv2-kit` keeps its
//! views in private submodules throughout, which is why a file walk keyed by
//! file stem cannot describe it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::index::Fallible;
use crate::tree::{Fs, Tree};

/// A module's `use` items: each alias with the path it names, and each
/// glob's path.
pub type Uses = (Vec<(String, Vec<String>)>, Vec<Vec<String>>);

/// One module of the crate, inline or from its own file.
pub struct Module {
    /// Path segments below the crate root; empty for `lib.rs`.
    pub segments: Vec<String>,
    /// Every segment from the root is `pub`, so an importer can name it.
    pub reachable: bool,
    pub items: Vec<syn::Item>,
    /// The file the items were read from.
    pub file: PathBuf,
    parent: Option<usize>,
    children: HashMap<String, usize>,
}

/// An item a public module exposes, with the module that defined it.
#[derive(Clone)]
pub struct Exposed {
    pub name: String,
    pub item: syn::Item,
    pub defined_in: usize,
}

#[derive(Default)]
pub struct Surface {
    pub modules: Vec<Module>,
}

impl Surface {
    /// Read the module tree under `src`. A `mod` whose file is missing is an
    /// error: the crate would not compile.
    pub fn read(src: &Path) -> Fallible<Self> {
        Self::read_crate(&Fs::new(Path::new("")), src, "lib.rs")
    }

    /// Read the crate whose root file is `src/<root>` (`lib.rs` or
    /// `main.rs`) from `tree`.
    pub fn read_crate(tree: &dyn Tree, src: &Path, root: &str) -> Fallible<Self> {
        let mut surface = Self::default();
        let lib = src.join(root);
        let items = parse(tree, &lib)?;
        surface.load(tree, Vec::new(), true, items, lib, src.to_path_buf(), None)?;
        Ok(surface)
    }

    #[expect(clippy::too_many_arguments, reason = "one recursive walk's state")]
    fn load(
        &mut self,
        tree: &dyn Tree,
        segments: Vec<String>,
        reachable: bool,
        items: Vec<syn::Item>,
        file: PathBuf,
        dir: PathBuf,
        parent: Option<usize>,
    ) -> Fallible<usize> {
        let at = self.modules.len();
        self.modules.push(Module {
            segments: segments.clone(),
            reachable,
            items: Vec::new(),
            file: file.clone(),
            parent,
            children: HashMap::new(),
        });
        // Rust resolves `#[path]` beside the declaring file, except inside an
        // inline `mod { }`, where it resolves under that module's directory.
        let inline = parent.is_some_and(|p| self.modules[p].file == file);
        let path_base = if inline {
            dir.clone()
        } else {
            file.parent().map(Path::to_path_buf).unwrap_or_default()
        };
        for item in &items {
            let syn::Item::Mod(module) = item else {
                continue;
            };
            if is_test(&module.attrs) {
                continue;
            }
            let name = module.ident.to_string();
            let public = matches!(module.vis, syn::Visibility::Public(_));
            let mut child_segments = segments.clone();
            child_segments.push(name.clone());
            let child_dir = dir.join(&name);
            let child = match &module.content {
                Some((_, inline)) => self.load(
                    tree,
                    child_segments,
                    reachable && public,
                    inline.clone(),
                    file.clone(),
                    child_dir,
                    Some(at),
                )?,
                None => {
                    let (path, child_dir) = match path_attr(&module.attrs) {
                        // A file loaded through `#[path]` owns its directory,
                        // as `mod.rs` does.
                        Some(relative) => {
                            let path = path_base.join(relative);
                            let owned = path.parent().map(Path::to_path_buf).unwrap_or_default();
                            (path, owned)
                        }
                        None => {
                            let flat = dir.join(format!("{name}.rs"));
                            let nested = child_dir.join("mod.rs");
                            (if tree.is_file(&flat) { flat } else { nested }, child_dir)
                        }
                    };
                    let child_items = parse(tree, &path)?;
                    self.load(
                        tree,
                        child_segments,
                        reachable && public,
                        child_items,
                        path,
                        child_dir,
                        Some(at),
                    )?
                }
            };
            self.modules[at].children.insert(name, child);
        }
        self.modules[at].items = items;
        Ok(at)
    }

    /// The `pub` items `module` defines plus those its `pub use` items bring
    /// in, under the name an importer uses.
    pub fn exposed(&self, module: usize) -> Vec<Exposed> {
        self.exposed_from(module, &mut Vec::new())
    }

    fn exposed_from(&self, module: usize, seen: &mut Vec<usize>) -> Vec<Exposed> {
        if seen.contains(&module) {
            return Vec::new();
        }
        seen.push(module);
        let mut out = Vec::new();
        for item in &self.modules[module].items {
            if let Some(name) = public_name(item) {
                out.push(Exposed {
                    name,
                    item: item.clone(),
                    defined_in: module,
                });
            }
        }
        for item in &self.modules[module].items {
            if let syn::Item::Use(used) = item
                && matches!(used.vis, syn::Visibility::Public(_))
            {
                self.use_tree(module, Some(module), &used.tree, seen, &mut out);
            }
        }
        seen.pop();
        out
    }

    /// `at` is the module the path so far names, `None` once it has left the
    /// crate (an external crate or an item rather than a module).
    fn use_tree(
        &self,
        from: usize,
        at: Option<usize>,
        tree: &syn::UseTree,
        seen: &mut Vec<usize>,
        out: &mut Vec<Exposed>,
    ) {
        let first = at == Some(from);
        match tree {
            syn::UseTree::Path(path) => {
                let segment = path.ident.to_string();
                let next = at.and_then(|m| match segment.as_str() {
                    "self" if first => Some(m),
                    "super" => self.modules[m].parent,
                    "crate" if first => Some(0),
                    name => self.modules[m].children.get(name).copied(),
                });
                self.use_tree(from, next, &path.tree, seen, out);
            }
            syn::UseTree::Name(name) => {
                if let Some(m) = at.filter(|_| !first) {
                    let name = name.ident.to_string();
                    out.extend(
                        self.exposed_from(m, seen)
                            .into_iter()
                            .filter(|e| e.name == name),
                    );
                }
            }
            syn::UseTree::Rename(rename) => {
                if let Some(m) = at.filter(|_| !first) {
                    let name = rename.ident.to_string();
                    let to = rename.rename.to_string();
                    out.extend(
                        self.exposed_from(m, seen)
                            .into_iter()
                            .filter(|e| e.name == name)
                            .map(|mut e| {
                                rename_item(&mut e.item, &to);
                                e.name = to.clone();
                                e
                            }),
                    );
                }
            }
            syn::UseTree::Glob(_) => {
                if let Some(m) = at.filter(|_| !first) {
                    out.extend(self.exposed_from(m, seen));
                }
            }
            syn::UseTree::Group(group) => {
                for tree in &group.items {
                    self.use_tree(from, at, tree, seen, out);
                }
            }
        }
    }

    /// Each reachable module's items as its importers see them: what it
    /// defines, plus what it re-exports out of private modules. Re-exports of
    /// an item already reachable where it is defined are left to that module,
    /// so nothing is indexed twice. The `impl` blocks of a re-exported type
    /// come with it, so its methods are documented.
    pub fn public_modules(&self) -> Vec<(usize, Vec<syn::Item>)> {
        let mut out = Vec::new();
        for (at, module) in self.modules.iter().enumerate() {
            if !module.reachable {
                continue;
            }
            let mut items = module.items.clone();
            for exposed in self.exposed(at) {
                if exposed.defined_in == at || self.modules[exposed.defined_in].reachable {
                    continue;
                }
                let original = item_ident(&exposed.item);
                items.push(exposed.item);
                items.extend(
                    self.modules[exposed.defined_in]
                        .items
                        .iter()
                        .filter(|i| impl_owner(i).is_some() && impl_owner(i) == original)
                        .cloned(),
                );
            }
            out.push((at, items));
        }
        out
    }
}

fn parse(tree: &dyn Tree, path: &Path) -> Fallible<Vec<syn::Item>> {
    let text = tree
        .read(path)
        .ok_or_else(|| format!("{}: not found", path.display()))?;
    Ok(syn::parse_file(&text)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .items)
}

/// The value of a `#[path = "..."]` attribute.
fn path_attr(attrs: &[syn::Attribute]) -> Option<String> {
    attrs.iter().find_map(|a| match &a.meta {
        syn::Meta::NameValue(nv) if nv.path.is_ident("path") => match &nv.value {
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(s),
                ..
            }) => Some(s.value()),
            _ => None,
        },
        _ => None,
    })
}

fn is_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg")
            && a.parse_args::<syn::Ident>()
                .is_ok_and(|ident| ident == "test")
    })
}

fn public_name(item: &syn::Item) -> Option<String> {
    let public = |vis: &syn::Visibility| matches!(vis, syn::Visibility::Public(_));
    match item {
        syn::Item::Fn(f) if public(&f.vis) => Some(f.sig.ident.to_string()),
        syn::Item::Enum(e) if public(&e.vis) => Some(e.ident.to_string()),
        syn::Item::Struct(s) if public(&s.vis) => Some(s.ident.to_string()),
        _ => None,
    }
}

fn item_ident(item: &syn::Item) -> Option<String> {
    match item {
        syn::Item::Fn(f) => Some(f.sig.ident.to_string()),
        syn::Item::Enum(e) => Some(e.ident.to_string()),
        syn::Item::Struct(s) => Some(s.ident.to_string()),
        _ => None,
    }
}

fn rename_item(item: &mut syn::Item, to: &str) {
    let ident = syn::Ident::new(to, proc_macro2::Span::call_site());
    match item {
        syn::Item::Fn(f) => f.sig.ident = ident,
        syn::Item::Enum(e) => e.ident = ident,
        syn::Item::Struct(s) => s.ident = ident,
        _ => {}
    }
}

fn impl_owner(item: &syn::Item) -> Option<String> {
    let syn::Item::Impl(block) = item else {
        return None;
    };
    let syn::Type::Path(path) = &*block.self_ty else {
        return None;
    };
    path.path.segments.last().map(|s| s.ident.to_string())
}

impl Surface {
    /// Every public `#[component]` fn an importer can reach: the module it
    /// is keyed at, the fn, and the module that defines it, whose `use`
    /// items say what the names in its body refer to.
    pub fn component_sources(&self) -> Vec<(usize, syn::ItemFn, usize)> {
        let mut out = Vec::new();
        for (at, module) in self.modules.iter().enumerate() {
            if !module.reachable {
                continue;
            }
            for exposed in self.exposed(at) {
                let foreign = exposed.defined_in != at;
                if foreign && self.modules[exposed.defined_in].reachable {
                    continue;
                }
                if let syn::Item::Fn(f) = exposed.item
                    && crate::index::has_attr(&f.attrs, "component")
                {
                    out.push((at, f, exposed.defined_in));
                }
            }
        }
        out
    }

    /// The `use` items of `module`, as alias → path, plus its glob paths.
    pub fn uses(&self, module: usize) -> Uses {
        fn walk(
            tree: &syn::UseTree,
            prefix: &mut Vec<String>,
            names: &mut Vec<(String, Vec<String>)>,
            globs: &mut Vec<Vec<String>>,
        ) {
            match tree {
                syn::UseTree::Path(path) => {
                    prefix.push(path.ident.to_string());
                    walk(&path.tree, prefix, names, globs);
                    prefix.pop();
                }
                syn::UseTree::Name(name) => {
                    let mut full = prefix.clone();
                    full.push(name.ident.to_string());
                    names.push((name.ident.to_string(), full));
                }
                syn::UseTree::Rename(rename) => {
                    let mut full = prefix.clone();
                    full.push(rename.ident.to_string());
                    names.push((rename.rename.to_string(), full));
                }
                syn::UseTree::Glob(_) => globs.push(prefix.clone()),
                syn::UseTree::Group(group) => {
                    for tree in &group.items {
                        walk(tree, prefix, names, globs);
                    }
                }
            }
        }
        let mut names = Vec::new();
        let mut globs = Vec::new();
        for item in &self.modules[module].items {
            if let syn::Item::Use(used) = item {
                walk(&used.tree, &mut Vec::new(), &mut names, &mut globs);
            }
        }
        (names, globs)
    }

    /// The absolute module path (`crate::a::b` as segments) a `use` path
    /// written in `module` starts from, for `self`, `super` and `crate`.
    pub fn absolute(&self, module: usize, path: &[String]) -> Option<Vec<String>> {
        let mut at = module;
        let mut rest = path;
        match path.first().map(String::as_str) {
            Some("crate") => {
                at = 0;
                rest = &path[1..];
            }
            Some("self") => rest = &path[1..],
            Some("super") => {
                while rest.first().map(String::as_str) == Some("super") {
                    at = self.modules[at].parent?;
                    rest = &rest[1..];
                }
            }
            Some(first) if self.modules[at].children.contains_key(first) => {}
            _ => return None,
        }
        let mut out = self.modules[at].segments.clone();
        out.extend(rest.iter().cloned());
        Some(out)
    }
}

impl Surface {
    /// The submodule `name` of `module`.
    pub fn child(&self, module: usize, name: &str) -> Option<usize> {
        self.modules[module].children.get(name).copied()
    }

    /// The module that holds the module at `segments` below the root.
    pub fn module_at(&self, segments: &[String]) -> Option<usize> {
        segments
            .iter()
            .try_fold(0, |at, segment| self.child(at, segment))
    }
}

/// `token_readiness_net` → `TokenReadinessNet`: the root a module is named for.
pub fn pascal(module: &str) -> String {
    module
        .split('_')
        .map(|part| {
            let mut chars = part.chars();
            chars
                .next()
                .map(|c| c.to_ascii_uppercase().to_string() + chars.as_str())
                .unwrap_or_default()
        })
        .collect()
}
