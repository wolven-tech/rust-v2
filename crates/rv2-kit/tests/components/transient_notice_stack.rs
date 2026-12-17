use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::transient_notice_stack::{HoldTime, tick};

#[test]
fn notice_timer_expires_and_infinite_holds() {
    let mut remaining = 200;
    assert!(!tick(&mut remaining, HoldTime::Millis(200), 100));
    assert!(tick(&mut remaining, HoldTime::Millis(200), 100));
    let mut forever = 0;
    assert!(!tick(&mut forever, HoldTime::Infinite, 100));
}

#[test]
fn notice_host_renders_two_live_regions() {
    let html = render(|| rsx! { rv2_kit::components::transient_notice_stack::NoticeHost {} });
    assert!(html.contains("aria-label=\"Notifications\""));
}

#[test]
fn notice_stack_at_bottom_centre_names_its_focus_key_and_sits_after_the_host_content() {
    use rv2_kit::components::transient_notice_stack::StackEdge;
    let html = render(|| {
        rsx! {
            rv2_kit::components::transient_notice_stack::NoticeHost {
                stack_edge: StackEdge::BottomCenter,
                focus_key: Some("n".to_string()),
                region_label: "Notices, press N to focus",
                p { "Host content" }
            }
        }
    });
    assert!(html.contains("data-edge=\"bottom-center\""));
    assert!(html.contains("aria-label=\"Notices, press N to focus\""));
    assert!(html.find("Host content") < html.find("data-edge=\"bottom-center\""));
}
