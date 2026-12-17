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
