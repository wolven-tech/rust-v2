//! The gates `rv2-shadcn` adds (ADR 006).
//!
//! - **No stray `sh:`.** Only `crates/rv2-shadcn/src` is compiled into
//!   `shadcn.css`, so an `sh:` class anywhere else matches no rule and renders
//!   unstyled with nothing failing. A token is `(^|\s)sh:[a-z\[\-]` inside
//!   any string literal: a class reaches the DOM through `format!`, an `if`
//!   branch or a helper as easily as through a `class:` value, so where the
//!   literal sits is not checked. `tooling/isa` implements a per-line copy for
//!   `rv2-isa check`.
//! - **No raw HTML in rv2-shadcn.** User input reaches the DOM only as text
//!   nodes and attribute values; `dangerous_inner_html` and its relatives
//!   (`kit_scan`'s `raw_html`) fail the gate.

use std::path::Path;
use std::process::Command;

use proc_macro2::{TokenStream, TokenTree};

/// Paths an `sh:` token may appear in: the crate itself, the index tool that
/// documents it, and this scanner and its fixtures.
pub const SH_ALLOWED: [&str; 4] = [
    "crates/rv2-shadcn/",
    "tooling/isa/",
    "tooling/xtask/src/shadcn_gates.rs",
    "tooling/xtask/tests/suite/shadcn_gates.rs",
];

/// Whether `text` holds an `sh:` class token.
pub fn has_sh_token(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut from = 0;
    while let Some(at) = text[from..].find("sh:") {
        let start = from + at;
        let boundary = start == 0 || bytes[start - 1].is_ascii_whitespace();
        let class_char = bytes
            .get(start + 3)
            .is_some_and(|ch| ch.is_ascii_lowercase() || *ch == b'[' || *ch == b'-');
        if boundary && class_char {
            return true;
        }
        from = start + 3;
    }
    false
}

/// The string value of a literal token, when it is a string literal.
fn string_value(literal: &proc_macro2::Literal) -> Option<String> {
    match syn::parse_str::<syn::Lit>(&literal.to_string()).ok()? {
        syn::Lit::Str(text) => Some(text.value()),
        _ => None,
    }
}

fn walk(stream: TokenStream, found: &mut Vec<String>) {
    for token in stream {
        match token {
            TokenTree::Group(group) => walk(group.stream(), found),
            TokenTree::Literal(literal) => {
                if let Some(text) = string_value(&literal)
                    && has_sh_token(&text)
                {
                    found.push(text);
                }
            }
            _ => {}
        }
    }
}

/// Every string literal in `code` that holds an `sh:` token.
pub fn sh_literals(code: &str) -> Result<Vec<String>, String> {
    let stream: TokenStream = code.parse().map_err(|error| format!("{error}"))?;
    let mut found = Vec::new();
    walk(stream, &mut found);
    Ok(found)
}

/// Whether `path` (relative to the root, `/`-separated) may hold `sh:` tokens.
pub fn sh_allowed(path: &str) -> bool {
    SH_ALLOWED.iter().any(|allowed| path.starts_with(allowed))
}

fn tracked_rust_files(root: &Path) -> crate::Fallible<Vec<String>> {
    let output = Command::new("git")
        .current_dir(root)
        .args(["ls-files", "-z", "--", "*.rs"])
        .output()?;
    if !output.status.success() {
        return Err("git ls-files failed".into());
    }
    Ok(String::from_utf8(output.stdout)?
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(str::to_string)
        .collect())
}

/// Fails on an `sh:` class token in a tracked `.rs` file outside the allow-list.
pub fn check_sh_tokens(root: &Path) -> crate::Fallible {
    let mut offenders = Vec::new();
    for path in tracked_rust_files(root)? {
        if sh_allowed(&path) {
            continue;
        }
        let Ok(code) = std::fs::read_to_string(root.join(&path)) else {
            continue;
        };
        for literal in sh_literals(&code).map_err(|error| format!("{path}: {error}"))? {
            offenders.push(format!("{path}: {literal:?}"));
        }
    }
    if offenders.is_empty() {
        println!("clean");
        return Ok(());
    }
    Err(format!(
        "sh: classes outside crates/rv2-shadcn match no rule (ADR 006)\n         {}\n         \
         pass unprefixed layout classes through the component's `class` prop instead",
        offenders.join("\n         ")
    )
    .into())
}

/// Fails on any raw-HTML API in `crates/rv2-shadcn/src`.
pub fn check_no_raw_html(root: &Path) -> crate::Fallible {
    let mut offenders = Vec::new();
    for path in crate::walk::files(&root.join("crates/rv2-shadcn/src"), Some("rs"))? {
        let code = std::fs::read_to_string(&path)?;
        let scan = crate::kit_scan::scan(&code, &std::collections::BTreeSet::new())
            .map_err(|error| format!("{}: {error}", path.display()))?;
        if scan.raw_html > 0 {
            let rel = path.strip_prefix(root).unwrap_or(&path);
            offenders.push(format!(
                "{}: {} raw HTML call(s)",
                rel.display(),
                scan.raw_html
            ));
        }
    }
    if offenders.is_empty() {
        println!("clean");
        return Ok(());
    }
    Err(format!(
        "rv2-shadcn writes HTML from a string\n         {}\n         \
         render user input as text nodes or attribute values (ADR 006, DOM)",
        offenders.join("\n         ")
    )
    .into())
}
