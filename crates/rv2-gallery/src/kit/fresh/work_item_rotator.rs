use dioxus::prelude::*;
use rv2_kit::agents::work_item_rotator::{
    Diff, Glyph, Owner, Priority, RefKind, RotatorVariant, WorkItem, WorkItemRotator, WorkRef,
};

use crate::kit::Item;

fn owner(id: &str, name: &str, color: &str, working: bool) -> Owner {
    Owner {
        id: id.into(),
        name: name.into(),
        color: Some(color.into()),
        working,
    }
}

fn reference(kind: RefKind, label: &str) -> Option<WorkRef> {
    Some(WorkRef {
        kind,
        label: label.into(),
    })
}

fn demo_items() -> Vec<WorkItem> {
    let mut retry = WorkItem::new("retry-budget", "Tighten the webhook retry budget");
    retry.text = Some("Retries back off per endpoint now. A stuck-queue test is next.".into());
    retry.icon = Some(Glyph::Fix);
    retry.reference = reference(RefKind::Pr, "#2231");
    retry.time = Some("4 min ago".into());
    retry.priority = Some(Priority::High);
    retry.users = Some(12_400);
    retry.owner = Some(owner("ferrule", "Ferrule", "var(--kit-id-1)", false));

    let mut saved = WorkItem::new("saved-search", "Saved searches for the invoice list");
    saved.text =
        Some("Filters persist in the URL. The same filters go into the CSV export.".into());
    saved.icon = Some(Glyph::Feature);
    saved.reference = reference(RefKind::Branch, "feat/saved-invoice-search");
    saved.time = Some("18 min ago".into());
    saved.diff = Some(Diff::Split { add: 214, del: 12 });
    saved.owner = Some(owner("tessel", "Tessel", "var(--kit-id-3)", false));

    let mut signing = WorkItem::new("signing-docs", "Document the webhook signing steps");
    signing.icon = Some(Glyph::Docs);
    signing.reference = reference(RefKind::Merged, "#2198");
    signing.time = Some("2 h ago".into());
    signing.priority = Some(Priority::Low);
    signing.owner = Some(owner("osprey", "Osprey", "var(--kit-id-4)", false));

    let mut watchdog = WorkItem::new("refresh-expiry", "Sessions expire during token refresh");
    watchdog.text =
        Some("Refresh tokens drop on a 401 race. A reproduction exists; the guard is next.".into());
    watchdog.icon = Some(Glyph::Fix);
    watchdog.reference = reference(RefKind::Branch, "fix/refresh-expiry-guard");
    watchdog.time = Some("just now".into());
    watchdog.priority = Some(Priority::Urgent);
    watchdog.owner = Some(owner("marlin", "Marlin", "var(--kit-id-2)", true));

    let mut checklist = WorkItem::new(
        "onboarding-sidebar",
        "Move the onboarding checklist to the sidebar",
    );
    checklist.icon = Some(Glyph::Upgrade);
    checklist.reference = reference(RefKind::Pr, "#2240");
    checklist.time = Some("1 h ago".into());
    checklist.priority = Some(Priority::Medium);
    checklist.users = Some(860);
    checklist.owner = Some(owner("quarry", "Quarry", "var(--kit-id-5)", false));

    let mut timezone = WorkItem::new("timezone-picker", "Add the timezone picker to scheduling");
    timezone.icon = Some(Glyph::Feature);
    timezone.reference = reference(RefKind::Pr, "#2246");
    timezone.time = Some("3 h ago".into());
    timezone.users = Some(3_100);
    timezone.owner = Some(owner("halyard", "Halyard", "var(--kit-id-6)", false));

    vec![retry, saved, signing, watchdog, checklist, timezone]
}

#[component]
pub fn WorkItemRotatorDemo() -> Element {
    let mut last = use_signal(String::new);
    let mut auto = use_signal(|| true);
    let auto_state = if auto() { "on" } else { "off" };
    rsx! {
        Item { slug: "work-item-rotator", name: "WorkItemRotator",
            button {
                r#type: "button",
                onclick: move |_| auto.set(!auto()),
                "Auto advance: {auto_state}"
            }
            p { "Last change: {last}" }
            WorkItemRotator {
                items: demo_items(),
                auto_advance: auto(),
                label: "Work in progress",
                on_change: move |(item, index): (WorkItem, usize)| {
                    last.set(format!("{}: {}", index + 1, item.title));
                },
            }
            WorkItemRotator {
                items: demo_items(),
                variant: RotatorVariant::Cycle,
                interval_ms: 4000,
                label: "Agent queue",
            }
            WorkItemRotator {
                items: demo_items().into_iter().take(1).collect::<Vec<WorkItem>>(),
                label: "Single item",
            }
            WorkItemRotator { label: "Empty queue" }
        }
    }
}
