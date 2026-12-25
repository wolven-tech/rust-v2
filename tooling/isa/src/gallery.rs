//! The gallery's `Entry` literals, read from `crates/rv2-gallery/src/registry.rs`
//! with `syn`. `rv2-isa` takes no dependency on the gallery crate: it would
//! pull Dioxus into a native tool that must build in any repository.

use serde::{Deserialize, Serialize};

pub const REGISTRY: &str = "crates/rv2-gallery/src/registry.rs";

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub slug: String,
    pub name: String,
    /// The sidebar group, `Group::Agents` → `Agents`.
    pub group: String,
    pub source: String,
    /// The Rust module path, `rv2_kit::agents::agent_clash_map`.
    pub module_path: String,
    pub spec: Option<String>,
}

/// Every `Entry { … }` literal in the registry source, in order.
pub fn entries(source: &str) -> Result<Vec<Entry>, syn::Error> {
    let file = syn::parse_file(source)?;
    let mut out = Vec::new();
    for item in &file.items {
        if let syn::Item::Static(item) = item
            && let syn::Expr::Reference(reference) = &*item.expr
            && let syn::Expr::Array(array) = &*reference.expr
        {
            out.extend(array.elems.iter().filter_map(entry));
        }
    }
    Ok(out)
}

fn entry(expr: &syn::Expr) -> Option<Entry> {
    let syn::Expr::Struct(literal) = expr else {
        return None;
    };
    if !literal.path.is_ident("Entry") {
        return None;
    }
    let field = |name: &str| {
        literal
            .fields
            .iter()
            .find(|f| matches!(&f.member, syn::Member::Named(i) if i == name))
            .map(|f| &f.expr)
    };
    let text = |name: &str| match field(name)? {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(s),
            ..
        }) => Some(s.value()),
        _ => None,
    };
    let variant = |name: &str| match field(name)? {
        syn::Expr::Path(path) => path.path.segments.last().map(|s| s.ident.to_string()),
        _ => None,
    };
    let spec = match field("spec")? {
        syn::Expr::Call(call) => match call.args.first()? {
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(s),
                ..
            }) => Some(s.value()),
            _ => None,
        },
        _ => None,
    };
    Some(Entry {
        slug: text("slug")?,
        name: text("name")?,
        group: variant("group")?,
        source: variant("source")?,
        module_path: text("module_path")?,
        spec,
    })
}
