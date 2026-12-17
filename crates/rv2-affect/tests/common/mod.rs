//! The SSR helper every test file here shares.

use dioxus::prelude::*;

/// Renders a component to HTML without a browser.
pub fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}
