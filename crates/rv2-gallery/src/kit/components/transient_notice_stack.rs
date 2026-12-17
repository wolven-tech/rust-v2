use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn NoticeTrigger(
    label: &'static str,
    title: &'static str,
    detail: &'static str,
    variant: rv2_kit::components::transient_notice_stack::NoticeVariant,
    undo: bool,
) -> Element {
    use rv2_kit::components::transient_notice_stack::{
        NoticeAction, NoticeOptions, NoticeVariant, use_notifier,
    };
    let notifier = use_notifier();
    rsx! {
        button {
            r#type: "button",
            onclick: move |_| {
                let action = if undo {
                    Some(NoticeAction { action_label: "Undo".into(), on_activate: Callback::new(|_| true) })
                } else if variant == NoticeVariant::Error {
                    Some(NoticeAction { action_label: "Retry upload".into(), on_activate: Callback::new(|_| false) })
                } else {
                    None
                };
                notifier.notify_with(title, NoticeOptions { detail_text: Some(detail.into()), variant, action, ..Default::default() });
            },
            "{label}"
        }
    }
}

#[component]
pub fn NoticeSeed() -> Element {
    use rv2_kit::components::transient_notice_stack::HoldTime;
    use rv2_kit::components::transient_notice_stack::{
        NoticeAction, NoticeOptions, NoticeVariant, use_notifier,
    };
    let notifier = use_notifier();
    let mut seeded = use_signal(|| false);
    let mut loading_id = use_signal(|| Option::<usize>::None);
    use_effect(move || {
        // Peek: the notifier reads signals while it works; a tracked read would seed again on each change.
        if *seeded.peek() {
            return;
        }
        seeded.set(true);
        // Oldest first: the loading message is the front card.
        notifier.notify_with(
            "Settings saved",
            NoticeOptions {
                detail_text: Some("Notifications are on for this workspace".into()),
                variant: NoticeVariant::Success,
                ..Default::default()
            },
        );
        notifier.notify_with(
            "Draft archived",
            NoticeOptions {
                detail_text: Some("Q3 pricing memo".into()),
                variant: NoticeVariant::Success,
                action: Some(NoticeAction {
                    action_label: "Undo".into(),
                    on_activate: Callback::new(|_| true),
                }),
                ..Default::default()
            },
        );
        let id = notifier.notify_with(
            "Exporting report",
            NoticeOptions {
                detail_text: Some("report-q3.xlsx".into()),
                variant: NoticeVariant::Loading,
                hold_time: Some(HoldTime::Infinite),
                ..Default::default()
            },
        );
        loading_id.set(Some(id));
    });
    rsx! {
        button {
            r#type: "button",
            onclick: move |_| {
                if let Some(id) = loading_id() {
                    notifier.notify_with(
                        "Export ready",
                        NoticeOptions {
                            message_id: Some(id),
                            detail_text: Some("report-q3.xlsx".into()),
                            variant: NoticeVariant::Success,
                            ..Default::default()
                        },
                    );
                }
            },
            "Resolve export"
        }
    }
}

#[component]
pub fn TransientNoticeStackDemo() -> Element {
    use rv2_kit::components::transient_notice_stack::{
        HoldTime, NoticeHost, NoticeVariant, StackEdge,
    };
    rsx! {
        Item { slug: "transient-notice-stack", name: "TransientNoticeStack",
            div { class: "gl-canvas", style: "min-height: 440px;",
                NoticeHost { stack_edge: StackEdge::BottomCenter, inside_parent: true, region_label: "Notices, press N to focus",
                    focus_key: Some("n".to_string()),
                    default_hold_time: HoldTime::Millis(60_000),
                    div {
                        style: "display: grid; gap: var(--kit-space-2); max-width: 360px; padding: var(--kit-space-3); border: 1px solid var(--kit-rule-soft); border-radius: var(--kit-radius-card); background: var(--kit-surface); color: var(--kit-ink); font-family: var(--kit-font);",
                        div { style: "font-weight: 600;", "report-q3.xlsx" }
                        div { style: "font-size: var(--kit-text-md); color: var(--kit-ink-muted);", "Q3 report · edited today" }
                        div { class: "gl-row",
                            NoticeTrigger { label: "Archive draft", title: "Draft archived", detail: "Q3 pricing memo", variant: NoticeVariant::Success, undo: true }
                            NoticeTrigger { label: "Save settings", title: "Settings saved", detail: "Notifications are on", variant: NoticeVariant::Success, undo: false }
                            NoticeTrigger { label: "Raise upload error", title: "Upload failed", detail: "report-q3.xlsx was not sent", variant: NoticeVariant::Error, undo: false }
                            NoticeSeed {}
                        }
                    }
                    p { style: "margin: 0; font-size: var(--kit-text-md); color: var(--kit-ink-muted);", "Press N to focus the newest notice." }
                }
            }
        }
    }
}
