//! Work item rotator: SSR renders of the main states, and pure logic.

use dioxus::prelude::*;
use rv2_kit::agents::work_item_rotator::{
    Diff, Glyph, Owner, Priority, RefKind, RotatorVariant, WorkItem, WorkItemRotator, WorkRef,
    card_depth, clamp_interval, counter_text, full_count, is_paused, key_target, short_count,
    slide_label, swipe_step, timer_step, wrap_index,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn owner(id: &str, name: &str, working: bool) -> Owner {
    Owner {
        id: id.into(),
        name: name.into(),
        color: Some("var(--kit-id-1)".into()),
        working,
    }
}

fn sample_items() -> Vec<WorkItem> {
    let mut relay = WorkItem::new("relay", "Tighten the webhook retry budget");
    relay.text = Some("Retries back off per endpoint. A test for the stuck queue is next.".into());
    relay.icon = Some(Glyph::Fix);
    relay.reference = Some(WorkRef {
        kind: RefKind::Pr,
        label: "#2231".into(),
    });
    relay.priority = Some(Priority::High);
    relay.users = Some(12_400);
    relay.owner = Some(owner("ferrule", "Ferrule", false));

    let mut saved = WorkItem::new("saved", "Saved searches for the invoice list");
    saved.icon = Some(Glyph::Feature);
    saved.reference = Some(WorkRef {
        kind: RefKind::Branch,
        label: "feat/saved-invoice-search".into(),
    });
    saved.diff = Some(Diff::Split { add: 214, del: 12 });
    saved.owner = Some(owner("tessel", "Tessel", false));

    let mut docs = WorkItem::new("docs", "Document the webhook signing steps");
    docs.icon = Some(Glyph::Docs);
    docs.reference = Some(WorkRef {
        kind: RefKind::Merged,
        label: "#2198".into(),
    });
    docs.priority = Some(Priority::Low);
    docs.time = Some("2 h ago".into());

    let mut watchdog = WorkItem::new("watchdog", "Sessions expire during token refresh");
    watchdog.icon = Some(Glyph::Fix);
    watchdog.reference = Some(WorkRef {
        kind: RefKind::Branch,
        label: "fix/refresh-expiry-guard".into(),
    });
    watchdog.priority = Some(Priority::Urgent);
    watchdog.owner = Some(owner("marlin", "Marlin", true));

    let mut onboarding = WorkItem::new("onboarding", "Move the checklist to the sidebar");
    onboarding.icon = Some(Glyph::Upgrade);
    onboarding.reference = Some(WorkRef {
        kind: RefKind::Pr,
        label: "#2240".into(),
    });
    onboarding.priority = Some(Priority::Medium);
    onboarding.users = Some(860);
    onboarding.owner = Some(owner("quarry", "Quarry", false));

    let mut timezone = WorkItem::new("timezone", "Add the timezone picker to scheduling");
    timezone.icon = Some(Glyph::Feature);
    timezone.reference = Some(WorkRef {
        kind: RefKind::Pr,
        label: "#2246".into(),
    });
    timezone.users = Some(3_100);
    timezone.owner = Some(owner("halyard", "Halyard", false));

    vec![relay, saved, docs, watchdog, onboarding, timezone]
}

fn stack_app() -> Element {
    rsx! { WorkItemRotator { items: sample_items() } }
}

fn cycle_app() -> Element {
    rsx! { WorkItemRotator { items: sample_items(), variant: RotatorVariant::Cycle } }
}

fn empty_app() -> Element {
    rsx! { WorkItemRotator { items: Vec::<WorkItem>::new() } }
}

fn single_app() -> Element {
    rsx! { WorkItemRotator { items: vec![WorkItem::new("only", "The only item")] } }
}

fn bare_app() -> Element {
    rsx! { WorkItemRotator { items: vec![WorkItem::new("bare", "Bare item")] } }
}

fn urgent_app() -> Element {
    let mut item = WorkItem::new("urgent", "Urgent work");
    item.priority = Some(Priority::Urgent);
    rsx! { WorkItemRotator { items: vec![item] } }
}

fn users_app() -> Element {
    let mut item = WorkItem::new("users", "Users work");
    item.users = Some(12_400);
    rsx! { WorkItemRotator { items: vec![item] } }
}

fn split_diff_app() -> Element {
    let mut item = WorkItem::new("diff", "Diff work");
    item.diff = Some(Diff::Split { add: 214, del: 12 });
    rsx! { WorkItemRotator { items: vec![item] } }
}

fn working_owner_app() -> Element {
    let mut item = WorkItem::new("owned", "Owned work");
    item.owner = Some(owner("marlin", "Marlin", true));
    rsx! { WorkItemRotator { items: vec![item] } }
}

fn idle_owner_app() -> Element {
    let mut item = WorkItem::new("owned", "Owned work");
    item.owner = Some(owner("marlin", "Marlin", false));
    rsx! { WorkItemRotator { items: vec![item] } }
}

fn merged_app() -> Element {
    let mut item = WorkItem::new("merged", "Merged work");
    item.reference = Some(WorkRef {
        kind: RefKind::Merged,
        label: "#2198".into(),
    });
    rsx! { WorkItemRotator { items: vec![item] } }
}

#[test]
fn stack_renders_region_counter_and_front_slide() {
    let html = render(stack_app);
    assert!(html.contains(r#"role="region""#));
    assert!(html.contains(r#"aria-roledescription="carousel""#));
    assert!(html.contains(r#"aria-label="Issues""#));
    assert!(html.contains("1 / 6"));
    assert!(html.contains(r#"aria-label="1 of 6: Tighten the webhook retry budget""#));
    assert!(html.contains(r#"data-front="true""#));
    assert!(html.contains(r#"aria-roledescription="slide""#));
    assert!(html.contains("Previous issue"));
    assert!(html.contains("Next issue"));
}

#[test]
fn stack_hides_cards_behind_the_front_from_assistive_tech() {
    let html = render(stack_app);
    assert!(html.matches(r#"aria-hidden="true""#).count() >= 3);
    assert!(html.contains("inert"));
}

#[test]
fn stack_marks_the_tab_stop_on_previous_only() {
    let html = render(stack_app);
    assert!(html.contains(r#"tabindex="0""#));
    assert!(html.contains(r#"tabindex="-1""#));
}

#[test]
fn empty_list_shows_zero_counter_with_both_controls_disabled() {
    let html = render(empty_app);
    assert!(html.contains("0 / 0"));
    assert!(html.matches("disabled").count() >= 2);
    assert!(!html.contains("kit-wir__card"));
}

#[test]
fn single_item_has_no_moving_controls() {
    let html = render(single_app);
    assert!(html.contains("1 / 1"));
    assert!(!html.contains("Previous issue"));
    assert!(!html.contains("Next issue"));
}

#[test]
fn cycle_renders_strips_for_neighbours_and_open_card() {
    let html = render(cycle_app);
    assert!(html.contains(r#"data-variant="cycle""#));
    assert!(html.matches("kit-wir__strip").count() >= 2);
    assert!(html.contains(r#"data-side="above""#));
    assert!(html.contains(r#"data-side="below""#));
    assert!(html.contains("kit-wir__open"));
    assert!(html.contains("Add the timezone picker to scheduling"));
    assert!(html.contains("Saved searches for the invoice list"));
    assert!(html.contains("Tighten the webhook retry budget"));
}

#[test]
fn urgent_priority_shows_all_bars_lit_and_the_word() {
    let html = render(urgent_app);
    assert!(html.contains(r#"data-level="urgent""#));
    assert!(html.contains(r#"data-urgent="true""#));
    assert!(html.contains(">Urgent<"));
    assert_eq!(html.matches(r#"data-lit="true""#).count(), 3);
}

#[test]
fn missing_priority_reads_as_medium() {
    let html = render(bare_app);
    assert!(html.contains(r#"data-level="medium""#));
    assert!(html.contains(">Medium<"));
}

#[test]
fn users_show_short_form_with_text_label() {
    let html = render(users_app);
    assert!(html.contains("12.4K"));
    assert!(html.contains("users"));
    assert!(html.contains("12,400 users"));
}

#[test]
fn split_diff_shows_signed_counts_with_text_labels() {
    let html = render(split_diff_app);
    assert!(html.contains("+214"));
    assert!(html.contains("\u{2212}12"));
    assert!(html.contains("added"));
    assert!(html.contains("removed"));
}

#[test]
fn working_owner_reads_is_on_it() {
    let html = render(working_owner_app);
    assert!(html.contains("Marlin"));
    assert!(html.contains("is on it"));
    assert!(html.contains(r#"data-working="true""#));
}

#[test]
fn idle_owner_names_only() {
    let html = render(idle_owner_app);
    assert!(html.contains("Marlin"));
    assert!(!html.contains("is on it"));
}

#[test]
fn merged_reference_carries_the_merged_marker() {
    let html = render(merged_app);
    assert!(html.contains("kit-wir__merged"));
    assert!(html.contains("#2198"));
}

#[test]
fn optional_fields_are_omitted_when_absent() {
    let html = render(bare_app);
    assert!(!html.contains("kit-wir__owner"));
    assert!(!html.contains("kit-wir__ref"));
    assert!(!html.contains("kit-wir__users"));
    assert!(!html.contains("kit-wir__diff"));
    assert!(!html.contains("kit-wir__time"));
    assert!(!html.contains("kit-wir__text"));
    assert!(!html.contains("kit-wir__tile"));
}

#[test]
fn interval_below_minimum_is_raised() {
    assert_eq!(clamp_interval(500), 1200);
    assert_eq!(clamp_interval(1199), 1200);
    assert_eq!(clamp_interval(1200), 1200);
    assert_eq!(clamp_interval(3200), 3200);
}

#[test]
fn wrap_moves_forward_and_back_at_the_ends() {
    assert_eq!(wrap_index(5, 6, 1), 0);
    assert_eq!(wrap_index(0, 6, -1), 5);
    assert_eq!(wrap_index(2, 6, 1), 3);
    assert_eq!(wrap_index(0, 0, 1), 0);
}

#[test]
fn arrow_home_and_end_keys_move_the_front() {
    assert_eq!(key_target(6, 2, "ArrowRight"), Some(3));
    assert_eq!(key_target(6, 2, "ArrowDown"), Some(3));
    assert_eq!(key_target(6, 2, "ArrowLeft"), Some(1));
    assert_eq!(key_target(6, 2, "ArrowUp"), Some(1));
    assert_eq!(key_target(6, 5, "ArrowRight"), Some(0));
    assert_eq!(key_target(6, 0, "ArrowLeft"), Some(5));
    assert_eq!(key_target(6, 4, "Home"), Some(0));
    assert_eq!(key_target(6, 1, "End"), Some(5));
    assert_eq!(key_target(6, 1, "Enter"), None);
    assert_eq!(key_target(0, 0, "Home"), None);
}

#[test]
fn leftward_swipe_goes_forward_and_rightward_goes_back() {
    assert_eq!(swipe_step(-80.0), Some(1));
    assert_eq!(swipe_step(80.0), Some(-1));
    assert_eq!(swipe_step(-48.0), Some(1));
}

#[test]
fn short_movement_is_a_tap() {
    assert_eq!(swipe_step(10.0), None);
    assert_eq!(swipe_step(-47.9), None);
    assert_eq!(swipe_step(0.0), None);
}

#[test]
fn counts_have_short_and_full_forms() {
    assert_eq!(short_count(12_400), "12.4K");
    assert_eq!(short_count(1_000), "1K");
    assert_eq!(short_count(999), "999");
    assert_eq!(short_count(1_000_000), "1M");
    assert_eq!(short_count(999_499), "999.5K");
    assert_eq!(full_count(12_400), "12,400");
    assert_eq!(full_count(999), "999");
}

#[test]
fn counter_reads_position_and_handles_empty_and_single() {
    assert_eq!(counter_text(0, 6), "1 / 6");
    assert_eq!(counter_text(5, 6), "6 / 6");
    assert_eq!(counter_text(0, 1), "1 / 1");
    assert_eq!(counter_text(0, 0), "0 / 0");
}

#[test]
fn slide_label_names_position_and_title() {
    assert_eq!(
        slide_label(2, 6, "Add CSV export"),
        "2 of 6: Add CSV export"
    );
}

#[test]
fn timer_accumulates_and_fires_once_per_interval() {
    assert_eq!(timer_step(0, 100, 1200), (100, false));
    assert_eq!(timer_step(1100, 100, 1200), (0, true));
    assert_eq!(timer_step(1150, 100, 1200), (0, true));
}

#[test]
fn any_pause_condition_holds_advance() {
    assert!(!is_paused(false, false, false, false));
    assert!(is_paused(true, false, false, false));
    assert!(is_paused(false, true, false, false));
    assert!(is_paused(false, false, true, false));
    assert!(is_paused(false, false, false, true));
}

#[test]
fn depth_counts_cards_behind_the_front_with_wrap() {
    assert_eq!(card_depth(6, 0, 0), 0);
    assert_eq!(card_depth(6, 0, 1), 1);
    assert_eq!(card_depth(6, 5, 0), 1);
    assert_eq!(card_depth(6, 5, 4), 5);
}

#[test]
fn priority_lights_bars_by_level() {
    assert_eq!(Priority::Low.lit_bars(), 1);
    assert_eq!(Priority::Medium.lit_bars(), 2);
    assert_eq!(Priority::High.lit_bars(), 3);
    assert_eq!(Priority::Urgent.lit_bars(), 3);
    assert_eq!(Priority::default(), Priority::Medium);
}

#[test]
fn new_item_omits_every_optional_field() {
    let item = WorkItem::new("id", "Title");
    assert!(item.text.is_none());
    assert!(item.icon.is_none());
    assert!(item.reference.is_none());
    assert!(item.priority.is_none());
    assert!(item.users.is_none());
    assert!(item.diff.is_none());
    assert!(item.owner.is_none());
}

#[test]
fn a_number_diff_converts_to_a_total() {
    assert_eq!(Diff::from(40), Diff::Total(40));
}
