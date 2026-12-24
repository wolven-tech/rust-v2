//! What one kit source file does that a strict page must know about.
//!
//! `syn` parses the file for its `use` items, which name the aliases an eval
//! can hide behind and the paths `kit-reach` follows. The counts come from the
//! file's whole token stream, because `syn` does not descend into macro bodies
//! and most of the kit's evals sit inside `rsx!` event handlers. Comments are
//! not tokens, so they never count; doc comments are `#[doc]` attributes, which
//! the walk skips.
//!
//! - `evals`: calls to an API that needs `'unsafe-eval'`: `document::eval` in
//!   any form, `Eval::new`, the `Title` component and `set_title` (dioxus-web
//!   implements both with an eval), `js_sys::eval`, `js_sys::Function`'s
//!   constructors, and the `_with_str` forms of `set_timeout`/`set_interval`.
//!   Three forms count as one eval each because a strict page cannot run them
//!   either and the scanner cannot read the script behind them: a
//!   `#[wasm_bindgen(inline_js = …)]` or `#[wasm_bindgen(module = …)]`
//!   attribute; a `Script` document component with inline contents, which
//!   dioxus-web appends to the head as a `script` element, unless a literal
//!   `type` makes it a data block such as JSON-LD; and a web-sys
//!   `create_element`/`create_element_ns` whose tag is `"script"` or not a
//!   string literal.
//! - `raw_html`: identifiers that write HTML from a string.
//! - `url_sinks`: `src`, `href`, `srcset`, `action` and `formaction` on a
//!   lowercase `rsx!` element, their web-sys setters, and `set_attribute` with
//!   one of those names or a computed one. A plain string literal and a const
//!   holding an `asset!` are skipped. `href` and `src` on the document
//!   components that write a head element (`Link`, `Script`, `Stylesheet`)
//!   count by the same rule, although their names are capitalised, and there a
//!   `data:` or `javascript:` literal counts too.

use std::collections::BTreeSet;
use std::str::FromStr;

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
use syn::visit::Visit;

const RAW_HTML: [&str; 8] = [
    "dangerous_inner_html",
    "set_inner_html",
    "inner_html",
    "set_outer_html",
    "insert_adjacent_html",
    "create_contextual_fragment",
    "DomParser",
    "parse_from_string",
];

const URL_ATTRIBUTES: [&str; 5] = ["src", "href", "srcset", "action", "formaction"];

/// The dioxus document components that write an element into the head.
const DOCUMENT_COMPONENTS: [&str; 3] = ["Link", "Script", "Stylesheet"];

const URL_SETTERS: [&str; 5] = [
    "set_src",
    "set_href",
    "set_srcset",
    "set_action",
    "set_form_action",
];

/// Lowercase words that may stand before a `{` in `rsx!` without being an
/// element.
const KEYWORDS: [&str; 24] = [
    "as", "async", "const", "dyn", "else", "enum", "fn", "for", "if", "impl", "in", "let", "loop",
    "match", "mod", "move", "mut", "pub", "ref", "return", "static", "struct", "unsafe", "while",
];

/// The counts and facts for one file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scan {
    pub evals: usize,
    pub raw_html: usize,
    pub url_sinks: usize,
    /// `--kit-*` custom properties the file sets.
    pub style_vars: BTreeSet<String>,
    /// Paths of the file's `asset!` consts that name a `.css` file.
    pub sheets: Vec<String>,
    /// Names of every const in the file initialised with `asset!`.
    pub asset_consts: BTreeSet<String>,
    /// Every path the file names that starts at `crate`, `super`, `self`,
    /// `rv2_kit` or `rv2_affect`, each with the inline module it sits in.
    pub reach: Vec<Reach>,
    /// Every full `use` path in the file, groups expanded, globs as `*`.
    pub uses: Vec<Vec<String>>,
}

/// A path that may lead to another kit file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reach {
    /// Inline modules (`mod name { … }`) around the path, outermost first.
    pub inline: Vec<String>,
    pub path: Vec<String>,
}

const REACH_ROOTS: [&str; 5] = ["crate", "super", "self", "rv2_kit", "rv2_affect"];

/// Scans `code`. `asset_consts` names the consts, anywhere in the crate, that
/// hold an `asset!`; an `rsx!` URL attribute naming one is not a sink.
pub fn scan(code: &str, asset_consts: &BTreeSet<String>) -> crate::Fallible<Scan> {
    let file = syn::parse_file(code).map_err(|error| error.to_string())?;
    let mut items = Items::default();
    items.visit_file(&file);

    let mut eval_aliases = BTreeSet::new();
    let mut document_names: BTreeSet<String> = ["document", "dioxus_document", "js_sys"]
        .into_iter()
        .map(str::to_string)
        .collect();
    for (_, path, alias) in &items.uses {
        let n = path.len();
        if n >= 2 && path[n - 1] == "eval" && document_names.contains(&path[n - 2]) {
            eval_aliases.insert(alias.clone());
        }
        if n >= 2 && path[n - 1] == "*" && (path[n - 2] == "document" || path[n - 2] == "js_sys") {
            eval_aliases.insert("eval".to_string());
        }
        if n >= 1 && path[n - 1] == "document" && alias != "document" {
            document_names.insert(alias.clone());
        }
    }

    let tokens = TokenStream::from_str(code).map_err(|error| error.to_string())?;
    let mut walk = Walk {
        eval_aliases,
        document_names,
        asset_consts,
        scan: Scan::default(),
    };
    walk.level(tokens, &mut Vec::new(), false, false);

    let mut scan = walk.scan;
    scan.sheets = items.sheets;
    scan.asset_consts = items.asset_consts;
    for (inline, path, _) in &items.uses {
        if path
            .first()
            .is_some_and(|root| REACH_ROOTS.contains(&root.as_str()))
        {
            scan.reach.push(Reach {
                inline: inline.clone(),
                path: path.iter().filter(|s| *s != "*").cloned().collect(),
            });
        }
    }
    scan.uses = items.uses.into_iter().map(|(_, path, _)| path).collect();
    Ok(scan)
}

/// `use` items, asset consts and the inline modules around them.
#[derive(Default)]
struct Items {
    inline: Vec<String>,
    /// (inline modules, full path, the name it binds)
    uses: Vec<(Vec<String>, Vec<String>, String)>,
    sheets: Vec<String>,
    asset_consts: BTreeSet<String>,
}

impl Items {
    fn tree(&mut self, prefix: &mut Vec<String>, tree: &syn::UseTree) {
        match tree {
            syn::UseTree::Path(path) => {
                prefix.push(path.ident.to_string());
                self.tree(prefix, &path.tree);
                prefix.pop();
            }
            syn::UseTree::Name(name) => {
                let ident = name.ident.to_string();
                let mut full = prefix.clone();
                let alias = if ident == "self" {
                    prefix.last().cloned().unwrap_or_default()
                } else {
                    full.push(ident.clone());
                    ident
                };
                self.uses.push((self.inline.clone(), full, alias));
            }
            syn::UseTree::Rename(rename) => {
                let mut full = prefix.clone();
                if rename.ident != "self" {
                    full.push(rename.ident.to_string());
                }
                self.uses
                    .push((self.inline.clone(), full, rename.rename.to_string()));
            }
            syn::UseTree::Glob(_) => {
                let mut full = prefix.clone();
                full.push("*".to_string());
                self.uses.push((self.inline.clone(), full, "*".to_string()));
            }
            syn::UseTree::Group(group) => {
                for item in &group.items {
                    self.tree(prefix, item);
                }
            }
        }
    }
}

impl<'ast> Visit<'ast> for Items {
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        self.tree(&mut Vec::new(), &item.tree);
    }

    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        if item.content.is_some() {
            self.inline.push(item.ident.to_string());
            syn::visit::visit_item_mod(self, item);
            self.inline.pop();
        }
    }

    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        if let syn::Expr::Macro(mac) = item.expr.as_ref()
            && mac
                .mac
                .path
                .segments
                .last()
                .is_some_and(|s| s.ident == "asset")
        {
            self.asset_consts.insert(item.ident.to_string());
            if let Some(TokenTree::Literal(lit)) = mac.mac.tokens.clone().into_iter().next()
                && let Some(path) = string_value(&lit.to_string())
                && path.ends_with(".css")
            {
                self.sheets.push(path);
            }
        }
        syn::visit::visit_item_const(self, item);
    }
}

/// The text of a plain (non-raw) string literal, as written.
fn string_value(literal: &str) -> Option<String> {
    let inner = literal.strip_prefix('"')?.strip_suffix('"')?;
    Some(inner.to_string())
}

fn is_string(literal: &str) -> bool {
    literal.starts_with('"') || literal.starts_with("r\"") || literal.starts_with("r#")
}

/// True when a string literal holds a `{…}` interpolation.
fn interpolates(literal: &str) -> bool {
    literal.replace("{{", "").replace("}}", "").contains('{')
}

fn style_names(literal: &str, into: &mut BTreeSet<String>) {
    let mut rest = literal;
    while let Some(at) = rest.find("--kit-") {
        let tail = &rest[at..];
        let len = tail
            .char_indices()
            .skip(6)
            .find(|(_, c)| !(c.is_ascii_alphanumeric() || *c == '-' || *c == '_'))
            .map_or(tail.len(), |(i, _)| i);
        if len > 6 && tail[len..].trim_start().starts_with(':') {
            into.insert(tail[..len].to_string());
        }
        rest = &tail[len.max(6)..];
    }
}

/// True when an attribute body is `wasm_bindgen(…)` naming `inline_js` or
/// `module`, at any depth, so `cfg_attr(…, wasm_bindgen(inline_js = …))` counts.
fn loads_js(attribute: TokenStream) -> bool {
    let tokens: Vec<TokenTree> = attribute.into_iter().collect();
    tokens.iter().enumerate().any(|(i, token)| match token {
        TokenTree::Ident(id) if id == "wasm_bindgen" => match tokens.get(i + 1) {
            Some(TokenTree::Group(args)) if args.delimiter() == Delimiter::Parenthesis => {
                let args: Vec<TokenTree> = args.stream().into_iter().collect();
                args.iter().enumerate().any(|(j, arg)| {
                    matches!(arg, TokenTree::Ident(key) if key == "inline_js" || key == "module")
                        && punct(args.get(j + 1), '=')
                })
            }
            _ => false,
        },
        TokenTree::Group(inner) => loads_js(inner.stream()),
        _ => false,
    })
}

/// True when argument `index` of a call is `"script"` or not a string literal.
fn script_tag(args: TokenStream, index: usize) -> bool {
    let mut current = Vec::new();
    let mut parts = Vec::new();
    for token in args {
        if matches!(&token, TokenTree::Punct(p) if p.as_char() == ',') {
            parts.push(std::mem::take(&mut current));
        } else {
            current.push(token);
        }
    }
    parts.push(current);
    match parts.get(index).map(Vec::as_slice) {
        Some([TokenTree::Literal(lit)]) => match string_value(&lit.to_string()) {
            Some(tag) => tag.eq_ignore_ascii_case("script"),
            None => true,
        },
        _ => true,
    }
}

/// True when a `Script` body sets `type` to a literal that makes the element a
/// data block (`application/ld+json`, say): the browser never runs its text, so
/// `script-src` does not apply. A computed `type` is assumed to run.
fn data_block(body: &[TokenTree]) -> bool {
    body.iter().enumerate().any(|(i, token)| {
        matches!(token, TokenTree::Ident(id) if id == "r#type" || id == "type")
            && lone_colon(body, i + 1)
            && match body.get(i + 2) {
                Some(TokenTree::Literal(lit)) => {
                    string_value(&lit.to_string()).is_some_and(|kind| {
                        let kind = kind.trim().to_ascii_lowercase();
                        !(kind.is_empty()
                            || ["module", "importmap", "speculationrules"].contains(&kind.as_str())
                            || ["javascript", "ecmascript", "jscript", "livescript"]
                                .iter()
                                .any(|js| kind.contains(js)))
                    })
                }
                _ => false,
            }
            && !matches!(body.get(i + 3), Some(t) if !matches!(t, TokenTree::Punct(p) if p.as_char() == ','))
    })
}

/// A literal URL whose scheme runs script or inlines a document.
fn scheme_literal(value: &[&TokenTree]) -> bool {
    match value {
        [TokenTree::Literal(lit)] => string_value(&lit.to_string()).is_some_and(|url| {
            let url = url.trim_start().to_ascii_lowercase();
            url.starts_with("data:") || url.starts_with("javascript:")
        }),
        _ => false,
    }
}

struct Walk<'a> {
    eval_aliases: BTreeSet<String>,
    document_names: BTreeSet<String>,
    asset_consts: &'a BTreeSet<String>,
    scan: Scan,
}

fn ident(tree: Option<&TokenTree>) -> Option<String> {
    match tree {
        Some(TokenTree::Ident(ident)) => Some(ident.to_string()),
        _ => None,
    }
}

fn punct(tree: Option<&TokenTree>, ch: char) -> bool {
    matches!(tree, Some(TokenTree::Punct(p)) if p.as_char() == ch)
}

fn group(tree: Option<&TokenTree>, delimiter: Delimiter) -> bool {
    matches!(tree, Some(TokenTree::Group(g)) if g.delimiter() == delimiter)
}

/// True when the two tokens before `i` are `::`.
fn path_sep_before(tokens: &[TokenTree], i: usize) -> bool {
    i >= 2 && punct(tokens.get(i - 1), ':') && punct(tokens.get(i - 2), ':')
}

/// True when `tokens[i]` and `tokens[i + 1]` are `::`.
fn path_sep_at(tokens: &[TokenTree], i: usize) -> bool {
    matches!(tokens.get(i), Some(TokenTree::Punct(p)) if p.as_char() == ':' && p.spacing() == Spacing::Joint)
        && punct(tokens.get(i + 1), ':')
}

/// A single `:` at `i` (an attribute or field separator, not half of `::`).
fn lone_colon(tokens: &[TokenTree], i: usize) -> bool {
    matches!(tokens.get(i), Some(TokenTree::Punct(p)) if p.as_char() == ':' && p.spacing() == Spacing::Alone)
        && !(i > 0
            && matches!(tokens.get(i - 1), Some(TokenTree::Punct(p)) if p.as_char() == ':' && p.spacing() == Spacing::Joint))
}

/// True when a `#` at `i` opens a doc attribute; returns how many tokens it spans.
fn doc_attribute(tokens: &[TokenTree], i: usize) -> Option<usize> {
    if !punct(tokens.get(i), '#') {
        return None;
    }
    let bang = usize::from(punct(tokens.get(i + 1), '!'));
    match tokens.get(i + 1 + bang) {
        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Bracket => {
            let first = g.stream().into_iter().next();
            (ident(first.as_ref()).as_deref() == Some("doc")).then_some(2 + bang)
        }
        _ => None,
    }
}

impl Walk<'_> {
    /// Walks one level of tokens. `in_rsx` is true inside an `rsx!` body;
    /// `element` is true when this level is a lowercase element's body.
    fn level(
        &mut self,
        stream: TokenStream,
        inline: &mut Vec<String>,
        in_rsx: bool,
        element: bool,
    ) {
        let tokens: Vec<TokenTree> = stream.into_iter().collect();
        if element {
            self.attributes(&tokens);
        }
        let mut i = 0;
        while i < tokens.len() {
            if let Some(span) = doc_attribute(&tokens, i) {
                i += span;
                continue;
            }
            match &tokens[i] {
                TokenTree::Ident(id) if id == "use" => {
                    while i < tokens.len() && !punct(tokens.get(i), ';') {
                        i += 1;
                    }
                }
                TokenTree::Ident(id)
                    if id == "mod" && group(tokens.get(i + 2), Delimiter::Brace) =>
                {
                    if let (Some(name), Some(TokenTree::Group(body))) =
                        (ident(tokens.get(i + 1)), tokens.get(i + 2))
                    {
                        inline.push(name);
                        self.level(body.stream(), inline, in_rsx, false);
                        inline.pop();
                    }
                    i += 2;
                }
                TokenTree::Ident(_) => self.ident(&tokens, i, inline),
                TokenTree::Literal(lit) => {
                    let text = lit.to_string();
                    if is_string(&text) {
                        style_names(&text, &mut self.scan.style_vars);
                    }
                }
                TokenTree::Group(g) => {
                    let opens_rsx = i >= 2
                        && punct(tokens.get(i - 1), '!')
                        && ident(tokens.get(i - 2)).as_deref() == Some("rsx");
                    let child_rsx = in_rsx || opens_rsx;
                    let is_element = in_rsx
                        && g.delimiter() == Delimiter::Brace
                        && i >= 1
                        && Self::element_name(&tokens, i - 1);
                    if g.delimiter() == Delimiter::Brace
                        && i >= 1
                        && let Some(component) = Self::document_component(&tokens, i - 1)
                    {
                        self.document_body(&component, g.stream());
                    }
                    if g.delimiter() == Delimiter::Bracket
                        && i >= 1
                        && punct(tokens.get(i - 1), '#')
                        && loads_js(g.stream())
                    {
                        self.scan.evals += 1;
                    }
                    self.level(g.stream(), inline, child_rsx, is_element);
                }
                TokenTree::Punct(_) => {}
            }
            i += 1;
        }
    }

    /// True when `tokens[at]` names a lowercase HTML element whose body follows.
    fn element_name(tokens: &[TokenTree], at: usize) -> bool {
        let Some(name) = ident(tokens.get(at)) else {
            return false;
        };
        if !name.starts_with(|c: char| c.is_ascii_lowercase()) || KEYWORDS.contains(&name.as_str())
        {
            return false;
        }
        if path_sep_before(tokens, at) {
            return false;
        }
        match at.checked_sub(1).and_then(|p| tokens.get(p)) {
            None => true,
            Some(TokenTree::Punct(p)) => p.as_char() == ',',
            Some(TokenTree::Group(_) | TokenTree::Literal(_)) => true,
            Some(TokenTree::Ident(_)) => false,
        }
    }

    /// The document component `tokens[at]` names, when its body follows: a path
    /// ending `document::Link` (or `Script`, `Stylesheet`), or the bare name.
    fn document_component(tokens: &[TokenTree], at: usize) -> Option<String> {
        let name = ident(tokens.get(at))?;
        if !DOCUMENT_COMPONENTS.contains(&name.as_str()) {
            return None;
        }
        if path_sep_before(tokens, at) {
            let owner = at.checked_sub(3).and_then(|p| ident(tokens.get(p)));
            return owner
                .is_some_and(|o| o == "document" || o == "dioxus_document")
                .then_some(name);
        }
        Some(name)
    }

    /// `href` and `src` on a document component, and a `Script`'s inline contents.
    fn document_body(&mut self, component: &str, body: TokenStream) {
        let tokens: Vec<TokenTree> = body.into_iter().collect();
        let runs = component == "Script" && !data_block(&tokens);
        let mut i = 0;
        while i < tokens.len() {
            let name = match &tokens[i] {
                TokenTree::Ident(id) => Some(id.to_string()),
                TokenTree::Literal(lit) => string_value(&lit.to_string()),
                _ => None,
            };
            let attribute = name.is_some() && lone_colon(&tokens, i + 1);
            if !attribute {
                // Anything that is not `name: value` is a child: the script's text.
                if runs && !punct(tokens.get(i), ',') {
                    self.scan.evals += 1;
                    return;
                }
                i += 1;
                continue;
            }
            let value: Vec<&TokenTree> = tokens[i + 2..]
                .iter()
                .take_while(|t| !matches!(t, TokenTree::Punct(p) if p.as_char() == ','))
                .collect();
            let name = name.unwrap_or_default();
            if (name == "href" || name == "src")
                && (!self.safe_value(&value) || scheme_literal(&value))
            {
                self.scan.url_sinks += 1;
            }
            i += 2 + value.len();
        }
    }

    /// URL attributes at the top level of a lowercase element's body.
    fn attributes(&mut self, tokens: &[TokenTree]) {
        for i in 0..tokens.len() {
            let starts = i == 0 || punct(tokens.get(i - 1), ',');
            if !starts {
                continue;
            }
            let name = match &tokens[i] {
                TokenTree::Ident(id) => id.to_string(),
                TokenTree::Literal(lit) => string_value(&lit.to_string()).unwrap_or_default(),
                _ => continue,
            };
            if !URL_ATTRIBUTES.contains(&name.as_str()) {
                continue;
            }
            let shorthand = matches!(tokens[i], TokenTree::Ident(_))
                && (i + 1 == tokens.len() || punct(tokens.get(i + 1), ','));
            if shorthand {
                self.scan.url_sinks += 1;
                continue;
            }
            if !lone_colon(tokens, i + 1) {
                continue;
            }
            let value: Vec<&TokenTree> = tokens[i + 2..]
                .iter()
                .take_while(|t| !matches!(t, TokenTree::Punct(p) if p.as_char() == ','))
                .collect();
            if !self.safe_value(&value) {
                self.scan.url_sinks += 1;
            }
        }
    }

    /// A string literal with no interpolation, or a path naming an asset const.
    fn safe_value(&self, value: &[&TokenTree]) -> bool {
        match value {
            [TokenTree::Literal(lit)] => {
                let text = lit.to_string();
                is_string(&text) && !interpolates(&text)
            }
            [.., TokenTree::Ident(last)] => {
                value.iter().all(|t| match t {
                    TokenTree::Ident(_) => true,
                    TokenTree::Punct(p) => p.as_char() == ':',
                    _ => false,
                }) && self.asset_consts.contains(&last.to_string())
            }
            _ => false,
        }
    }

    fn ident(&mut self, tokens: &[TokenTree], i: usize, inline: &[String]) {
        let name = ident(tokens.get(i)).unwrap_or_default();
        let after_sep = path_sep_before(tokens, i);
        let segment_before = if after_sep && i >= 3 {
            ident(tokens.get(i - 3))
        } else {
            None
        };
        let calls = group(tokens.get(i + 1), Delimiter::Parenthesis);
        let after_dot = i >= 1 && punct(tokens.get(i - 1), '.');

        let eval = match name.as_str() {
            "eval" if after_sep => segment_before
                .as_ref()
                .is_some_and(|s| self.document_names.contains(s)),
            "eval" if after_dot => {
                i >= 3
                    && matches!(tokens.get(i - 2), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis && g.stream().is_empty())
                    && ident(tokens.get(i - 3)).is_some_and(|s| self.document_names.contains(&s))
            }
            "new" => after_sep && segment_before.as_deref() == Some("Eval"),
            "new_no_args" | "new_with_args" => {
                after_sep && segment_before.as_deref() == Some("Function")
            }
            "Title" if after_sep => matches!(
                segment_before.as_deref(),
                Some("document" | "prelude" | "dioxus_document")
            ),
            "Title" => {
                let declared = i >= 1
                    && matches!(
                        ident(tokens.get(i - 1)).as_deref(),
                        Some("struct" | "enum" | "fn")
                    );
                !declared
                    && (group(tokens.get(i + 1), Delimiter::Brace)
                        || group(tokens.get(i + 1), Delimiter::Parenthesis))
            }
            "set_title" => calls,
            n if (n.starts_with("set_timeout") || n.starts_with("set_interval"))
                && n.contains("_with_str") =>
            {
                true
            }
            "create_element" | "create_element_ns" => match tokens.get(i + 1) {
                Some(TokenTree::Group(args)) if calls => {
                    script_tag(args.stream(), usize::from(name == "create_element_ns"))
                }
                _ => false,
            },
            n => !after_sep && !after_dot && calls && self.eval_aliases.contains(n),
        };
        if eval {
            self.scan.evals += 1;
        }

        if RAW_HTML.contains(&name.as_str()) {
            self.scan.raw_html += 1;
        }
        if URL_SETTERS.contains(&name.as_str()) {
            self.scan.url_sinks += 1;
        }
        if name == "set_attribute"
            && let Some(TokenTree::Group(args)) = tokens.get(i + 1)
            && args.delimiter() == Delimiter::Parenthesis
        {
            let first: Vec<TokenTree> = args.stream().into_iter().take(2).collect();
            let literal_name = match first.as_slice() {
                [TokenTree::Literal(lit), ..] => string_value(&lit.to_string()),
                _ => None,
            };
            let computed = !matches!(
                first.as_slice(),
                [TokenTree::Literal(_)] | [TokenTree::Literal(_), TokenTree::Punct(_)]
            );
            if computed || literal_name.is_some_and(|n| URL_ATTRIBUTES.contains(&n.as_str())) {
                self.scan.url_sinks += 1;
            }
        }

        if REACH_ROOTS.contains(&name.as_str()) && !after_sep && path_sep_at(tokens, i + 1) {
            let mut path = vec![name];
            let mut at = i + 1;
            while path_sep_at(tokens, at) {
                match ident(tokens.get(at + 2)) {
                    Some(next) => path.push(next),
                    None => break,
                }
                at += 3;
            }
            self.scan.reach.push(Reach {
                inline: inline.to_vec(),
                path,
            });
        }
    }
}
