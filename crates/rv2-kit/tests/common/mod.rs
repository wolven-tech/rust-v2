//! Helpers every kit test target shares. Each target uses some of them, not all.

#![allow(dead_code)]

use dioxus::prelude::*;

/// Renders a component to HTML without a browser.
pub fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

/// How many times `needle` occurs in `html`.
pub fn count(html: &str, needle: &str) -> usize {
    html.matches(needle).count()
}

/// The stylesheet's declarations for one selector, joined onto one line so a check can read them whole.
pub fn rule_body(css: &str, selector: &str) -> String {
    let start = css
        .find(selector)
        .unwrap_or_else(|| panic!("no rule for {selector}"));
    let open = start + css[start..].find('{').expect("rule opens");
    let close = open + css[open..].find('}').expect("rule closes");
    css[open + 1..close]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The declarations of the first `{selector} {` rule, as written.
pub fn css_rule<'a>(css: &'a str, selector: &str) -> &'a str {
    css.split(&format!("{selector} {{"))
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .unwrap_or_else(|| panic!("rule {selector} missing"))
}

/// The first `{selector} {` rule from its selector up to, not including, its closing brace.
pub fn css_block<'a>(css: &'a str, selector: &str) -> &'a str {
    let start = css
        .find(&format!("{selector} {{"))
        .unwrap_or_else(|| panic!("no rule for {selector}"));
    let end = css[start..]
        .find('}')
        .map(|i| start + i)
        .unwrap_or(css.len());
    &css[start..end]
}

/// Every `id="…"` value that occurs more than once in `html`.
pub fn duplicate_ids(html: &str) -> Vec<String> {
    let mut seen: Vec<&str> = html
        .split(" id=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect();
    seen.sort_unstable();
    let mut dups: Vec<String> = seen
        .windows(2)
        .filter(|pair| pair[0] == pair[1])
        .map(|pair| pair[0].to_string())
        .collect();
    dups.dedup();
    dups
}
