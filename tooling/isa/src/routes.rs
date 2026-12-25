//! An app's routed pages, read from its `#[derive(Routable)]` enum (006,
//! "Terms", "Routed pages").

use proc_macro2::TokenTree;
use quote::ToTokens;
use syn::punctuated::Punctuated;

use crate::library::Library;
use crate::product::{App, Fid, Product, Target};
use crate::tree::Tree;

/// The marker a route line, or the line directly above it, carries to waive
/// the composition conditions: `isa-compose-ok: <kind> <why>`.
pub const WAIVER: &str = "isa-compose-ok:";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiver {
    pub kind: String,
    pub why: String,
}

#[derive(Debug, Clone)]
pub struct Route {
    /// As declared, with every `#[nest]` and `#[child]` prefix.
    pub path: String,
    /// The component's name as the enum writes it.
    pub component: String,
    /// `None` when the name resolves to no product component.
    pub fid: Option<Fid>,
    pub waiver: Option<Waiver>,
}

impl Route {
    /// The route is the enum's catch-all (`/:..segments`).
    pub fn catch_all(&self) -> bool {
        self.path.split('/').any(|s| s.starts_with(":.."))
    }
}

#[derive(Debug, Default)]
pub struct Routes {
    pub pages: Vec<Route>,
    pub layouts: Vec<Fid>,
    /// Neither a `Routable` enum nor a launch call was found.
    pub no_router: bool,
}

/// The pages of `app`: its `Routable` enum, else the component its
/// `main.rs` launches, at `/`.
pub fn of(tree: &dyn Tree, product: &Product, library: &Library, app: &App) -> Routes {
    let mut routes = Routes::default();
    let found = app
        .crates
        .iter()
        .find_map(|&c| find_enum(product, c, None).map(|(m, e)| (c, m, e)));
    if let Some((c, m, item)) = found {
        let mut walk = Walk {
            tree,
            product,
            library,
            routes: &mut routes,
            used_lines: Vec::new(),
        };
        walk.enumeration(c, m, &item, "");
        return routes;
    }
    let bin = app.crates.iter().copied().find(|&c| product.crates[c].bin);
    match bin.and_then(|c| launched(product, library, c)) {
        Some((component, fid)) => routes.pages.push(Route {
            path: "/".to_string(),
            component,
            fid,
            waiver: None,
        }),
        None => routes.no_router = true,
    }
    routes
}

/// The `Routable` enum in crate `c`, by name when given.
fn find_enum(product: &Product, c: usize, name: Option<&str>) -> Option<(usize, syn::ItemEnum)> {
    product.crates[c]
        .surface
        .modules
        .iter()
        .enumerate()
        .find_map(|(m, module)| {
            module.items.iter().find_map(|item| match item {
                syn::Item::Enum(e)
                    if derives_routable(&e.attrs) && name.is_none_or(|n| e.ident == n) =>
                {
                    Some((m, e.clone()))
                }
                _ => None,
            })
        })
}

fn derives_routable(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("derive")
            && a.meta
                .to_token_stream()
                .into_iter()
                .any(|t| tokens_mention(&t, "Routable"))
    })
}

fn tokens_mention(token: &TokenTree, name: &str) -> bool {
    match token {
        TokenTree::Ident(i) => i == name,
        TokenTree::Group(g) => g.stream().into_iter().any(|t| tokens_mention(&t, name)),
        _ => false,
    }
}

struct Walk<'a> {
    tree: &'a dyn Tree,
    product: &'a Product,
    library: &'a Library,
    routes: &'a mut Routes,
    /// Route lines already matched to a variant, per file.
    used_lines: Vec<(std::path::PathBuf, usize)>,
}

impl Walk<'_> {
    fn enumeration(&mut self, c: usize, m: usize, item: &syn::ItemEnum, prefix: &str) {
        let mut nests: Vec<String> = Vec::new();
        for variant in &item.variants {
            for attr in &variant.attrs {
                let name = attr
                    .path()
                    .get_ident()
                    .map(ToString::to_string)
                    .unwrap_or_default();
                let args = arguments(attr);
                let joined = || format!("{prefix}{}", nests.concat());
                match name.as_str() {
                    "nest" => nests.push(first_string(&args).unwrap_or_default()),
                    "end_nest" => {
                        nests.pop();
                    }
                    "layout" => {
                        if let Some(path) = args.iter().find_map(expr_path)
                            && let Some(Target::Product(fid)) =
                                self.product.resolve(self.library, c, m, &path)
                        {
                            self.routes.layouts.push(fid);
                        }
                    }
                    "route" => {
                        let declared = first_string(&args).unwrap_or_default();
                        let path = args
                            .iter()
                            .skip(1)
                            .find_map(expr_path)
                            .unwrap_or_else(|| vec![variant.ident.to_string()]);
                        let fid = match self.product.resolve(self.library, c, m, &path) {
                            Some(Target::Product(fid)) => Some(fid),
                            _ => None,
                        };
                        let waiver = self.waiver(c, m, &declared);
                        self.routes.pages.push(Route {
                            path: join(&joined(), &declared),
                            component: path.join("::"),
                            fid,
                            waiver,
                        });
                    }
                    "child" => {
                        let declared = first_string(&args).unwrap_or_default();
                        let nested = variant.fields.iter().find_map(|f| {
                            f.ty.to_token_stream()
                                .into_iter()
                                .filter_map(|t| match t {
                                    TokenTree::Ident(i) => Some(i.to_string()),
                                    _ => None,
                                })
                                .last()
                        });
                        let found = nested.and_then(|n| {
                            self.product.crates.iter().enumerate().find_map(|(k, _)| {
                                find_enum(self.product, k, Some(&n)).map(|e| (k, e))
                            })
                        });
                        if let Some((k, (km, e))) = found {
                            let prefix = join(&joined(), &declared);
                            let prefix = prefix.trim_end_matches('/').to_string();
                            self.enumeration(k, km, &e, &prefix);
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// The waiver on the `#[route("<declared>"…)]` line or the comment line
    /// above it. Comments are not tokens, so the module's file is read again.
    fn waiver(&mut self, c: usize, m: usize, declared: &str) -> Option<Waiver> {
        let file = self.product.crates[c].surface.modules[m].file.clone();
        let text = self.tree.read(&file)?;
        let lines: Vec<&str> = text.lines().collect();
        let needle = format!("\"{declared}\"");
        let at = lines.iter().enumerate().position(|(i, line)| {
            line.contains("#[route(")
                && line.contains(&needle)
                && !self.used_lines.contains(&(file.clone(), i))
        })?;
        self.used_lines.push((file, at));
        let own = parse_waiver(lines[at]);
        let above = at
            .checked_sub(1)
            .map(|i| lines[i])
            .filter(|l| l.trim_start().starts_with("//"))
            .and_then(parse_waiver);
        own.or(above)
    }
}

pub fn parse_waiver(line: &str) -> Option<Waiver> {
    let at = line.find(WAIVER)?;
    let rest = line[at + WAIVER.len()..].trim();
    let (kind, why) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    Some(Waiver {
        kind: kind.to_string(),
        why: why.trim().to_string(),
    })
}

fn arguments(attr: &syn::Attribute) -> Vec<syn::Expr> {
    attr.parse_args_with(Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated)
        .map(|p| p.into_iter().collect())
        .unwrap_or_default()
}

fn first_string(args: &[syn::Expr]) -> Option<String> {
    match args.first()? {
        syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(s),
            ..
        }) => Some(s.value()),
        _ => None,
    }
}

fn expr_path(expr: &syn::Expr) -> Option<Vec<String>> {
    match expr {
        syn::Expr::Path(p) => Some(
            p.path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect(),
        ),
        _ => None,
    }
}

/// `prefix` and `path` as one declared path.
fn join(prefix: &str, path: &str) -> String {
    if prefix.is_empty() {
        return path.to_string();
    }
    let joined = format!("{prefix}{path}");
    match joined.strip_suffix('/') {
        Some(trimmed) if !trimmed.is_empty() => trimmed.to_string(),
        _ => joined,
    }
}

/// The component `main.rs` passes to `dioxus::launch` or
/// `LaunchBuilder…launch`.
fn launched(product: &Product, library: &Library, c: usize) -> Option<(String, Option<Fid>)> {
    let root = &product.crates[c].surface.modules[0];
    for item in &root.items {
        let syn::Item::Fn(f) = item else { continue };
        if let Some(path) = launch_argument(f.block.to_token_stream()) {
            let fid = match product.resolve(library, c, 0, &path) {
                Some(Target::Product(fid)) => Some(fid),
                _ => None,
            };
            return Some((path.join("::"), fid));
        }
    }
    None
}

fn launch_argument(tokens: proc_macro2::TokenStream) -> Option<Vec<String>> {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    for (i, token) in tokens.iter().enumerate() {
        match token {
            TokenTree::Ident(ident) if ident == "launch" => {
                if let Some(TokenTree::Group(args)) = tokens.get(i + 1)
                    && args.delimiter() == proc_macro2::Delimiter::Parenthesis
                {
                    let path: Vec<String> = args
                        .stream()
                        .into_iter()
                        .filter_map(|t| match t {
                            TokenTree::Ident(i) => Some(i.to_string()),
                            _ => None,
                        })
                        .collect();
                    if !path.is_empty() {
                        return Some(path);
                    }
                }
            }
            TokenTree::Group(group) => {
                if let Some(found) = launch_argument(group.stream()) {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}
