//! Amendment 9 (dark theme and narrow widths). SSR markup and stylesheet text are the
//! only things asserted here; layout at 390 and colour contrast are checked in the browser.

use crate::common::render;
use dioxus::prelude::*;

fn ready_app() -> Element {
    rsx! {
        rv2_kit::screens::assistant_ready_step::AssistantReadyStep {
            source_domains: vec!["example.com".to_string()],
            on_finish: move |_| {},
            on_edit: move |_| {},
        }
    }
}

fn ready_long_handover_app() -> Element {
    rsx! {
        rv2_kit::screens::assistant_ready_step::AssistantReadyStep {
            source_domains: vec!["example.com".to_string()],
            handover_to: "desk.route.nine@support.example.com/queue/priority/overflow",
            on_finish: move |_| {},
            on_edit: move |_| {},
        }
    }
}

#[test]
fn ready_summary_shows_each_default_value_in_full_beside_its_edit_control() {
    let html = render(ready_app);
    assert!(html.contains("nobody; it answers itself"));
    assert!(html.contains("example.com"));
    assert!(html.contains("aria-label=\"Edit hands over to\""));
}

#[test]
fn ready_long_handover_address_is_present_in_full() {
    let html = render(ready_long_handover_app);
    assert!(html.contains("desk.route.nine@support.example.com/queue/priority/overflow"));
}

#[test]
fn ready_preview_follows_the_open_dashboard_button_and_is_hidden_from_assistive_tech() {
    let html = render(ready_app);
    let button = html.find("Open dashboard").expect("button");
    let preview = html.find("kit-onb__preview-wrap").expect("preview");
    assert!(button < preview);
    assert!(html[preview..].contains("aria-hidden=\"true\""));
}

#[test]
fn ready_values_wrap_at_phone_width_and_the_summary_is_edged_in_dark() {
    let css = include_str!("../../assets/assistant-ready-step.css");
    assert!(css.contains("overflow-wrap: anywhere"));
    assert!(css.contains("[data-theme=\"dark\"] .kit-rd"));
}
