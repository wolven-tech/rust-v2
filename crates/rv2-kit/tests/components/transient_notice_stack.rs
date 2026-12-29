use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::transient_notice_stack::{
    HoldTime, Notice, NoticeVariant, focus_key_script, tick, tick_shown,
};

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
    assert!(html.contains("role=\"status\""));
    assert!(html.contains("aria-live=\"polite\""));
    assert!(html.contains("role=\"alert\""));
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
    let content = html.find("Host content").expect("host content renders");
    let stack = html
        .find("data-edge=\"bottom-center\"")
        .expect("stack renders");
    assert!(content < stack);
}

fn notice(id: usize, remaining_ms: u32) -> Notice {
    Notice {
        notice_id: id,
        title: format!("Notice {id}"),
        detail_text: None,
        variant: NoticeVariant::Standard,
        action: None,
        hold: HoldTime::Millis(remaining_ms),
        stack_key: None,
        remaining_ms,
    }
}

#[test]
fn notices_past_the_visible_limit_keep_their_time_while_the_shown_ones_expire() {
    let mut notices: Vec<Notice> = (1..=5).map(|id| notice(id, 100)).collect();
    tick_shown(&mut notices, None, 3, 100);
    let left: Vec<(usize, u32)> = notices
        .iter()
        .map(|n| (n.notice_id, n.remaining_ms))
        .collect();
    assert_eq!(left, vec![(4, 100), (5, 100)]);
}

#[test]
fn the_focus_key_listener_removes_itself_once_its_region_is_gone() {
    let js = focus_key_script("n", "kit-tns-7");
    assert!(js.contains("window.addEventListener('keydown', h)"));
    assert!(js.contains("window.removeEventListener('keydown', h)"));
    assert!(js.contains("\"kit-tns-7\""));
}
