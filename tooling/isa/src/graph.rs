//! `docs/design-system/kit-graph.json`: the library as a graph (006, "The
//! knowledge graph"), so an agent can walk from a block to its parts and to
//! what each part is built from.
//!
//! `composes` comes from source: component A composes B when A's body names
//! B. Thirteen names exist in more than one crate (`Button`, `Dialog`,
//! `Popover` …), so a bare name is resolved the way the compiler resolves it:
//! through the file's `use` items first, then to the same crate, and dropped
//! when it is still ambiguous. A wrong edge would send an agent to another
//! crate's props.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use serde::{Deserialize, Serialize};

use crate::index::{Component, Fallible, KIT_CRATE, KIT_SRC};
use crate::library::{CRATES, Library, group_of};
use crate::surface::{Surface, Uses};

pub const GRAPH: &str = "docs/design-system/kit-graph.json";

/// Serialized as node-link JSON (`nodes`, `links` with `source` and
/// `target`), the shape graphify and networkx read, so
/// `graphify merge-graphs` can fold it into a repository graph.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct Graph {
    pub nodes: Vec<Node>,
    #[serde(rename = "links")]
    pub edges: Vec<Edge>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Node {
    /// A component's key; `crate:`, `intent:`, `spec:` or `group:` plus the
    /// name for the others.
    pub id: String,
    /// `component`, `crate`, `intent`, `spec` or `group`.
    pub kind: String,
    pub label: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Edge {
    /// `in_crate`, `in_group`, `part_of`, `specified_by`, `implements`,
    /// `alternative_to` or `composes`.
    #[serde(rename = "relation")]
    pub kind: String,
    #[serde(rename = "source")]
    pub from: String,
    #[serde(rename = "target")]
    pub to: String,
}

impl Graph {
    pub fn to_json(&self) -> String {
        let mut json = serde_json::to_string_pretty(self).expect("the graph serializes");
        json.push('\n');
        json
    }

    pub fn from_json(json: &str) -> Fallible<Self> {
        Ok(serde_json::from_str(json)?)
    }

    /// Edges of `kind` leaving `id`.
    pub fn out(&self, id: &str, kind: &str) -> Vec<&str> {
        self.edges
            .iter()
            .filter(|e| e.kind == kind && e.from == id)
            .map(|e| e.to.as_str())
            .collect()
    }

    /// Edges of `kind` arriving at `id`.
    pub fn into(&self, id: &str, kind: &str) -> Vec<&str> {
        self.edges
            .iter()
            .filter(|e| e.kind == kind && e.to == id)
            .map(|e| e.from.as_str())
            .collect()
    }
}

/// The graph of `library`, reading each crate's source under `root` for
/// `composes`.
pub fn build(root: &Path, library: &Library) -> Fallible<Graph> {
    let mut nodes = BTreeSet::new();
    let mut edges = BTreeSet::new();
    let node = |id: String, kind: &str, label: &str| Node {
        id,
        kind: kind.to_string(),
        label: label.to_string(),
    };
    let edge = |kind: &str, from: &str, to: &str| Edge {
        kind: kind.to_string(),
        from: from.to_string(),
        to: to.to_string(),
    };

    for c in library.components() {
        nodes.insert(node(c.key.clone(), "component", &c.name));
        let krate = format!("crate:{}", c.crate_name);
        nodes.insert(node(krate.clone(), "crate", &c.crate_name));
        edges.insert(edge("in_crate", &c.key, &krate));
        if c.crate_name != KIT_CRATE {
            let group = group_of(c);
            let id = format!("group:{group}");
            nodes.insert(node(id.clone(), "group", &group));
            edges.insert(edge("in_group", &c.key, &id));
        }
        if let Some(root) = &c.root {
            edges.insert(edge("part_of", &c.key, root));
        } else if let Some(spec) = &c.spec {
            let id = format!("spec:{spec}");
            nodes.insert(node(id.clone(), "spec", spec));
            edges.insert(edge("specified_by", &c.key, &id));
        }
        if c.crate_name == KIT_CRATE
            && let Some(intent) = &c.intent
        {
            let id = format!("intent:{intent}");
            nodes.insert(node(id.clone(), "intent", intent));
            edges.insert(edge("implements", &c.key, &id));
        }
    }
    for row in &library.equivalents {
        let id = format!("intent:{}", row.intent);
        nodes.insert(node(id.clone(), "intent", &row.intent));
        let keys: Vec<&String> = row.keys().collect();
        for key in &keys {
            edges.insert(edge("implements", key, &id));
        }
        for (i, a) in keys.iter().enumerate() {
            for b in &keys[i + 1..] {
                let (from, to) = if a < b { (a, b) } else { (b, a) };
                edges.insert(edge("alternative_to", from, to));
            }
        }
    }
    for (from, to) in composes(root, library)? {
        edges.insert(edge("composes", &from, &to));
    }
    Ok(Graph {
        nodes: nodes.into_iter().collect(),
        edges: edges.into_iter().collect(),
    })
}

/// Every `(A, B)` where A's body names B, as keys.
pub fn composes(root: &Path, library: &Library) -> Fallible<Vec<(String, String)>> {
    let mut by_name: BTreeMap<(&str, &str), Vec<&Component>> = BTreeMap::new();
    for c in library.components() {
        by_name
            .entry((c.crate_name.as_str(), c.name.as_str()))
            .or_default()
            .push(c);
    }
    let names: BTreeSet<&str> = library.components().map(|c| c.name.as_str()).collect();
    let crates: Vec<(&str, &str)> = std::iter::once((KIT_CRATE, KIT_SRC))
        .chain(CRATES.iter().map(|k| (k.name, k.src)))
        .collect();
    let mut out = Vec::new();
    for (krate, src) in crates {
        let src = root.join(src);
        if !src.join("lib.rs").is_file() {
            continue;
        }
        let surface = Surface::read(&src)?;
        let resolver = Resolver {
            krate,
            surface: &surface,
            by_name: &by_name,
        };
        for (at, f, defined_in) in surface.component_sources() {
            let module = surface.modules[at].segments.join("::");
            let name = f.sig.ident.to_string();
            let Some(from) = by_name
                .get(&(krate, name.as_str()))
                .and_then(|cs| cs.iter().find(|c| c.module == module))
            else {
                continue;
            };
            let uses = surface.uses(defined_in);
            let mut paths = Vec::new();
            paths_in(f.block.to_token_stream(), &mut paths);
            let mut seen = BTreeSet::new();
            for path in paths {
                let last = path.last().map(String::as_str).unwrap_or_default();
                if !names.contains(last) {
                    continue;
                }
                if let Some(to) = resolver.resolve(defined_in, &uses, &path)
                    && to != from.key
                    && seen.insert(to.clone())
                {
                    out.push((from.key.clone(), to));
                }
            }
        }
    }
    Ok(out)
}

struct Resolver<'a> {
    krate: &'a str,
    surface: &'a Surface,
    by_name: &'a BTreeMap<(&'a str, &'a str), Vec<&'a Component>>,
}

impl Resolver<'_> {
    fn resolve(&self, module: usize, uses: &Uses, path: &[String]) -> Option<String> {
        let (names, globs) = uses;
        let first = path.first()?;
        let aliased = names.iter().find(|(alias, _)| alias == first);
        if path.len() > 1 || aliased.is_some() {
            let full: Vec<String> = match aliased {
                Some((_, to)) => to.iter().chain(&path[1..]).cloned().collect(),
                None => path.to_vec(),
            };
            return self.absolute(module, &full);
        }
        let mut found: BTreeSet<String> = globs
            .iter()
            .filter_map(|glob| {
                let mut full = glob.clone();
                full.push(first.clone());
                self.absolute(module, &full)
            })
            .collect();
        if found.len() == 1 {
            return found.pop_first();
        }
        if found.len() > 1 {
            return None;
        }
        // Not imported: the compiler would only find it in the same crate.
        let module_path = self.surface.modules[module].segments.join("::");
        let same = self.by_name.get(&(self.krate, first.as_str()))?;
        match same.as_slice() {
            [one] => Some(one.key.clone()),
            many => {
                let near: Vec<&&Component> = many
                    .iter()
                    .filter(|c| within(&module_path, &c.module))
                    .collect();
                match near.as_slice() {
                    [one] => Some(one.key.clone()),
                    _ => None,
                }
            }
        }
    }

    /// A path written in `module` to the one component it names.
    fn absolute(&self, module: usize, path: &[String]) -> Option<String> {
        let (krate, inner) = match path.first().map(String::as_str)? {
            first if first.starts_with("rv2_") => {
                (crate_named(&first.replace('_', "-"))?, path[1..].to_vec())
            }
            _ => (self.krate, self.surface.absolute(module, path)?),
        };
        let (name, modules) = inner.split_last()?;
        let candidates = self.by_name.get(&(krate, name.as_str()))?;
        let at = modules.join("::");
        let exact: Vec<&&Component> = candidates.iter().filter(|c| c.module == at).collect();
        match (exact.as_slice(), candidates.as_slice()) {
            ([one], _) => Some(one.key.clone()),
            (_, [one]) => Some(one.key.clone()),
            _ => None,
        }
    }
}

/// `module` is `ancestor` or sits below it, compared by segment.
fn within(module: &str, ancestor: &str) -> bool {
    ancestor.is_empty() || module == ancestor || module.starts_with(&format!("{ancestor}::"))
}

fn crate_named(name: &str) -> Option<&'static str> {
    std::iter::once(KIT_CRATE)
        .chain(CRATES.iter().map(|k| k.name))
        .find(|k| *k == name)
}

/// Every `a::b::C` and bare `C` in `tokens`, as segments.
pub(crate) fn paths_in(tokens: TokenStream, into: &mut Vec<Vec<String>>) {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    let mut i = 0;
    while i < tokens.len() {
        match &tokens[i] {
            TokenTree::Ident(ident) => {
                let mut path = vec![ident.to_string()];
                while let (
                    Some(TokenTree::Punct(a)),
                    Some(TokenTree::Punct(b)),
                    Some(TokenTree::Ident(next)),
                ) = (tokens.get(i + 1), tokens.get(i + 2), tokens.get(i + 3))
                {
                    if a.as_char() != ':' || b.as_char() != ':' {
                        break;
                    }
                    path.push(next.to_string());
                    i += 3;
                }
                into.push(path);
            }
            TokenTree::Group(group) => paths_in(group.stream(), into),
            _ => {}
        }
        i += 1;
    }
}

/// `related`'s answer: a component's neighbours by edge kind.
pub fn related<'a>(library: &'a Library, key: &str) -> Vec<(&'static str, Vec<&'a str>)> {
    let graph = &library.graph;
    let mut alternatives = graph.out(key, "alternative_to");
    alternatives.extend(graph.into(key, "alternative_to"));
    vec![
        ("parts", graph.into(key, "part_of")),
        ("part of", graph.out(key, "part_of")),
        ("composes", graph.out(key, "composes")),
        ("composed by", graph.into(key, "composes")),
        ("alternatives", alternatives),
    ]
}
