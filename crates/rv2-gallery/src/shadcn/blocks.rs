//! Demos for rv2-shadcn's blocks, each in a frame that contains its
//! full-page layout.

use dioxus::prelude::*;
use rv2_shadcn::blocks::{
    dashboard_01, login_01, login_02, login_03, login_04, login_05, sidebar_01, sidebar_02,
    sidebar_03, sidebar_04, sidebar_05, sidebar_06, sidebar_07, sidebar_08, sidebar_09, sidebar_10,
    sidebar_11, sidebar_12, sidebar_13, sidebar_14, sidebar_15, sidebar_16, signup_01, signup_02,
    signup_03, signup_04, signup_05,
};

use rv2_shadcn::ShadcnTheme;

/// A full-page block in a page-sized frame, with no card around it: a card's
/// padding would narrow the block below the width the preview claims.
/// `.gl-page` keeps the block's fixed parts inside the frame and its
/// `min-h-svh` root at the frame's height (gallery.css).
#[component]
fn Block(name: &'static str, children: Element) -> Element {
    rsx! {
        ShadcnTheme {}
        article { class: "gl-item",
            h3 { "{name}" }
            div { class: "gl-page", {children} }
        }
    }
}

pub fn Login01Demo() -> Element {
    rsx! { Block { name: "Login01", login_01::Login01 {} } }
}
pub fn Login02Demo() -> Element {
    rsx! { Block { name: "Login02", login_02::Login02 {} } }
}
pub fn Login03Demo() -> Element {
    rsx! { Block { name: "Login03", login_03::Login03 {} } }
}
pub fn Login04Demo() -> Element {
    rsx! { Block { name: "Login04", login_04::Login04 {} } }
}
pub fn Login05Demo() -> Element {
    rsx! { Block { name: "Login05", login_05::Login05 {} } }
}
pub fn Signup01Demo() -> Element {
    rsx! { Block { name: "Signup01", signup_01::Signup01 {} } }
}
pub fn Signup02Demo() -> Element {
    rsx! { Block { name: "Signup02", signup_02::Signup02 {} } }
}
pub fn Signup03Demo() -> Element {
    rsx! { Block { name: "Signup03", signup_03::Signup03 {} } }
}
pub fn Signup04Demo() -> Element {
    rsx! { Block { name: "Signup04", signup_04::Signup04 {} } }
}
pub fn Signup05Demo() -> Element {
    rsx! { Block { name: "Signup05", signup_05::Signup05 {} } }
}
pub fn Sidebar01Demo() -> Element {
    rsx! { Block { name: "Sidebar01", sidebar_01::Sidebar01 {} } }
}
pub fn Sidebar02Demo() -> Element {
    rsx! { Block { name: "Sidebar02", sidebar_02::Sidebar02 {} } }
}
pub fn Sidebar03Demo() -> Element {
    rsx! { Block { name: "Sidebar03", sidebar_03::Sidebar03 {} } }
}
pub fn Sidebar04Demo() -> Element {
    rsx! { Block { name: "Sidebar04", sidebar_04::Sidebar04 {} } }
}
pub fn Sidebar05Demo() -> Element {
    rsx! { Block { name: "Sidebar05", sidebar_05::Sidebar05 {} } }
}
pub fn Sidebar06Demo() -> Element {
    rsx! { Block { name: "Sidebar06", sidebar_06::Sidebar06 {} } }
}
pub fn Sidebar07Demo() -> Element {
    rsx! { Block { name: "Sidebar07", sidebar_07::Sidebar07 {} } }
}
pub fn Sidebar08Demo() -> Element {
    rsx! { Block { name: "Sidebar08", sidebar_08::Sidebar08 {} } }
}
pub fn Sidebar09Demo() -> Element {
    rsx! { Block { name: "Sidebar09", sidebar_09::Sidebar09 {} } }
}
pub fn Sidebar10Demo() -> Element {
    rsx! { Block { name: "Sidebar10", sidebar_10::Sidebar10 {} } }
}
pub fn Sidebar11Demo() -> Element {
    rsx! { Block { name: "Sidebar11", sidebar_11::Sidebar11 {} } }
}
pub fn Sidebar12Demo() -> Element {
    rsx! { Block { name: "Sidebar12", sidebar_12::Sidebar12 {} } }
}
pub fn Sidebar13Demo() -> Element {
    rsx! { Block { name: "Sidebar13", sidebar_13::Sidebar13 {} } }
}
pub fn Sidebar14Demo() -> Element {
    rsx! { Block { name: "Sidebar14", sidebar_14::Sidebar14 {} } }
}
pub fn Sidebar15Demo() -> Element {
    rsx! { Block { name: "Sidebar15", sidebar_15::Sidebar15 {} } }
}
pub fn Sidebar16Demo() -> Element {
    rsx! { Block { name: "Sidebar16", sidebar_16::Sidebar16 {} } }
}
pub fn Dashboard01Demo() -> Element {
    rsx! { Block { name: "Dashboard01", dashboard_01::Dashboard01 {} } }
}
