//! Step item review at rest and in its states: SSR renders of the main states, then the pure logic behind them.

use dioxus::prelude::*;
use rv2_kit::screens::step_item_review::{
    Activity, DiffPart, Field, Item, Output, Step, StepItemReview, StepStatus, ask_placeholder,
    bar_percent, bar_style, changed_runs, clamp_list_width, default_item_key, format_duration,
    is_narrow, list_width_bounds, move_index, resolve_step_key, row_name, word_diff,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn output(body: &str, size: &str, flag: Option<&str>) -> Output {
    Output {
        body: body.into(),
        size_label: size.into(),
        flag: flag.map(String::from),
    }
}

fn item(key: &str, title: &str, size: Option<&str>, flag: Option<&str>, out: Output) -> Item {
    Item {
        key: key.into(),
        title: title.into(),
        size_label: size.map(String::from),
        flag: flag.map(String::from),
        input: vec![Field {
            name: "brief".into(),
            value: "Gift ideas under a price".into(),
        }],
        output: out,
        previous_output: Some(output("Last run text for the post", "24 characters", None)),
    }
}

fn activity(label: &str, ms: u64, why: Option<&str>) -> Activity {
    Activity {
        label: label.into(),
        duration_ms: ms,
        source: Some("Past posts".into()),
        note: None,
        why: why.map(String::from),
    }
}

/// Five steps; "Write post" needs a fix and its last item is flagged.
pub fn sample_steps() -> Vec<Step> {
    let write_items = vec![
        item(
            "brew",
            "Brewing at home: 3 mistakes",
            Some("612 chars"),
            None,
            output("Three small brew errors", "612 characters", None),
        ),
        item(
            "roaster",
            "Meet the roaster",
            Some("498 chars"),
            None,
            output("A short visit to the roastery", "498 characters", None),
        ),
        item(
            "gift",
            "Holiday gift guide",
            Some("1,240 chars"),
            Some("Over the 1,000-character limit for this channel"),
            output("Gift ideas for four budgets", "1,240 characters", None),
        ),
    ];
    let planning = Activity {
        label: "Planning".into(),
        duration_ms: 2_300,
        source: None,
        note: Some("Chose three price bands".into()),
        why: Some("Three bands keep the post inside the length limit".into()),
    };
    let write_activity = vec![
        activity("Looking at past posts", 420, None),
        activity("Reading the brand voice", 780, None),
        planning,
        activity("Writing", 4_100, None),
    ];
    let step = |key: &str, label: &str, status, items, activity| Step {
        key: key.into(),
        label: label.into(),
        status,
        items,
        model_tag: Some("model A".into()),
        activity,
    };
    vec![
        step("every", "Every Monday", StepStatus::Done, vec![], vec![]),
        step(
            "ideas",
            "Read ideas",
            StepStatus::Done,
            vec![item(
                "idea",
                "Idea list",
                None,
                None,
                output("Eight ideas", "8 items", None),
            )],
            vec![activity("Reading the list", 300, None)],
        ),
        step(
            "write",
            "Write post",
            StepStatus::NeedsFix,
            write_items,
            write_activity,
        ),
        step(
            "check",
            "Check post",
            StepStatus::NeedsFix,
            vec![item(
                "check1",
                "Length check",
                None,
                Some("Too long"),
                output("Length check pending", "0 characters", None),
            )],
            vec![activity("Counting", 150, None)],
        ),
        step(
            "save",
            "Save to sheet",
            StepStatus::Done,
            vec![item(
                "row",
                "Sheet row",
                None,
                None,
                output("Saved", "1 row", None),
            )],
            vec![activity("Appending", 900, None)],
        ),
    ]
}

fn rest_app() -> Element {
    rsx! {
        StepItemReview {
            run_title: "Weekly content posts",
            run_stamp: "Run 1284 · Monday, 08:10",
            run_number: 1284u32,
            steps: sample_steps(),
            default_step: Some("write".to_string()),
            answer: None,
        }
    }
}

fn empty_app() -> Element {
    rsx! {
        StepItemReview {
            run_title: "Weekly content posts",
            run_stamp: "Run 1285",
            run_number: 1285u32,
            steps: sample_steps(),
            default_step: Some("write".to_string()),
            empty: true,
        }
    }
}

fn loading_app() -> Element {
    rsx! {
        StepItemReview {
            run_title: "Weekly content posts",
            run_stamp: "Run 1284",
            run_number: 1284u32,
            steps: sample_steps(),
            default_step: Some("write".to_string()),
            loading: true,
        }
    }
}

fn done_app() -> Element {
    rsx! {
        StepItemReview {
            run_title: "Weekly content posts",
            run_stamp: "Run 1284",
            run_number: 1284u32,
            steps: sample_steps(),
            default_step: Some("ideas".to_string()),
        }
    }
}

#[test]
fn rest_state_opens_the_flagged_step_as_the_selected_tab() {
    let html = render(rest_app);
    assert!(html.contains("Write post"));
    assert!(html.contains("aria-label=\"Write post, needs a fix\""));
    assert!(html.contains("aria-selected=\"true\""));
}

#[test]
fn flagged_row_carries_the_badge_and_is_the_selected_row() {
    let html = render(rest_app);
    let row = html
        .find("Holiday gift guide, 1,240 chars, needs a fix")
        .expect("flagged row named with its fix word");
    assert!(html.contains("kit-sir__badge"));
    assert!(row > 0);
    assert!(html.contains("kit-sir__row is-selected"));
}

#[test]
fn flag_reason_sits_under_the_output_as_text() {
    let html = render(rest_app);
    let body = html
        .find("Gift ideas for four budgets")
        .expect("output body");
    let reason = html
        .find("Needs a fix: Over the 1,000-character limit")
        .expect("reason as text");
    assert!(body < reason);
}

#[test]
fn why_button_appears_only_on_the_row_with_a_reason() {
    let html = render(rest_app);
    assert_eq!(html.matches("class=\"kit-sir__why\"").count(), 1);
    assert!(html.contains("aria-label=\"Why: Planning\""));
}

#[test]
fn ask_field_placeholder_names_the_open_items_row() {
    let html = render(rest_app);
    assert!(html.contains("placeholder=\"Ask about row 3, Holiday gift guide\""));
}

#[test]
fn sidebar_starts_folded_and_the_steps_stay_in_one_tablist() {
    let html = render(rest_app);
    assert!(html.contains("data-open=\"false\""));
    assert!(!html.contains("Main menu"));
    assert_eq!(html.matches("role=\"tab\"").count(), 5);
}

#[test]
fn empty_run_says_it_has_not_happened_and_offers_to_run_the_step() {
    let html = render(empty_app);
    assert!(html.contains("This run has not happened yet."));
    assert!(html.contains("Run step"));
    assert!(html.contains("Every Monday"));
}

#[test]
fn loading_replaces_rows_and_values_but_keeps_the_heading() {
    let html = render(loading_app);
    assert!(html.contains("Write post"));
    assert!(!html.contains("kit-sir__row-title"));
    assert!(html.contains("kit-sir__ph--row"));
    assert!(html.contains("kit-sir__ph--line"));
    assert!(!html.contains("Gift ideas for four budgets"));
}

#[test]
fn done_step_shows_no_flag_text_or_badge() {
    let html = render(done_app);
    assert!(!html.contains("Needs a fix:"));
    assert!(!html.contains("kit-sir__badge"));
}

#[test]
fn separator_announces_its_bounds_and_list_width() {
    let html = render(rest_app);
    assert!(html.contains("role=\"separator\""));
    assert!(html.contains("aria-valuemin=\"220\""));
    assert!(html.contains("aria-valuenow=\"300\""));
}

#[test]
fn default_item_is_the_first_flagged_one() {
    let steps = sample_steps();
    let write = steps.iter().find(|s| s.key == "write").expect("write step");
    assert_eq!(default_item_key(&write.items).as_deref(), Some("gift"));
}

#[test]
fn default_item_falls_back_to_the_first_when_nothing_is_flagged() {
    let steps = sample_steps();
    let ideas = steps.iter().find(|s| s.key == "ideas").expect("ideas step");
    assert_eq!(default_item_key(&ideas.items).as_deref(), Some("idea"));
    assert_eq!(default_item_key(&[]), None);
}

#[test]
fn unknown_default_step_falls_back_to_the_first_step() {
    let steps = sample_steps();
    assert_eq!(
        resolve_step_key(&steps, Some("missing")).as_deref(),
        Some("every")
    );
    assert_eq!(
        resolve_step_key(&steps, Some("save")).as_deref(),
        Some("save")
    );
    assert_eq!(resolve_step_key(&steps, None).as_deref(), Some("every"));
}

#[test]
fn row_name_includes_title_size_and_the_needs_a_fix_word() {
    let steps = sample_steps();
    let write = steps.iter().find(|s| s.key == "write").expect("write step");
    assert_eq!(
        row_name(&write.items[2]),
        "Holiday gift guide, 1,240 chars, needs a fix"
    );
    assert_eq!(
        row_name(&write.items[0]),
        "Brewing at home: 3 mistakes, 612 chars"
    );
}

#[test]
fn durations_under_one_second_read_in_milliseconds_and_above_in_seconds() {
    assert_eq!(format_duration(0), "0 ms");
    assert_eq!(format_duration(999), "999 ms");
    assert_eq!(format_duration(1_000), "1.0 s");
    assert_eq!(format_duration(2_300), "2.3 s");
}

#[test]
fn activity_bars_share_one_axis_scaled_to_the_longest() {
    assert_eq!(bar_percent(4_100, 4_100), 100.0);
    assert_eq!(bar_percent(2_050, 4_100), 50.0);
    assert_eq!(bar_percent(10, 0), 0.0);
    assert_eq!(bar_style(2_050, 4_100), "width: 50.0%;");
}

#[test]
fn move_index_stays_inside_the_list() {
    assert_eq!(move_index(3, 0, -1), 0);
    assert_eq!(move_index(3, 2, 1), 2);
    assert_eq!(move_index(3, 0, 1), 1);
    assert_eq!(move_index(12, 1, 5), 6);
    assert_eq!(move_index(0, 0, 5), 0);
}

#[test]
fn list_width_is_clamped_so_the_detail_keeps_its_minimum() {
    let (min, max) = list_width_bounds(Some(800.0));
    assert_eq!(min, 220.0);
    assert_eq!(max, 440.0);
    assert_eq!(clamp_list_width(900.0, Some(800.0)), 440.0);
    assert_eq!(clamp_list_width(10.0, Some(800.0)), 220.0);
    assert_eq!(clamp_list_width(300.0, None), 300.0);
}

#[test]
fn narrow_is_below_the_tablet_breakpoint_and_unmeasured_is_wide() {
    assert!(is_narrow(Some(640.0)));
    assert!(!is_narrow(Some(768.0)));
    assert!(!is_narrow(None));
}

#[test]
fn ask_placeholder_names_the_row_number_and_title() {
    assert_eq!(
        ask_placeholder(4, "Holiday gift guide"),
        "Ask about row 4, Holiday gift guide"
    );
}

#[test]
fn word_diff_marks_removed_and_added_words_in_place() {
    let parts = word_diff("the quick brown fox", "the slow brown fox jumps");
    assert_eq!(
        parts,
        vec![
            DiffPart::Same("the".into()),
            DiffPart::Removed("quick".into()),
            DiffPart::Added("slow".into()),
            DiffPart::Same("brown".into()),
            DiffPart::Same("fox".into()),
            DiffPart::Added("jumps".into()),
        ]
    );
}

#[test]
fn word_diff_of_identical_text_has_no_changes() {
    let parts = word_diff("a b c", "a b c");
    assert!(parts.iter().all(|p| matches!(p, DiffPart::Same(_))));
    assert!(changed_runs(&parts).is_empty());
}

#[test]
fn changed_runs_pairs_each_removal_with_its_replacement() {
    let parts = word_diff("the quick brown fox", "the slow brown fox jumps");
    assert_eq!(
        changed_runs(&parts),
        vec![
            ("quick".to_string(), "slow".to_string()),
            (String::new(), "jumps".to_string()),
        ]
    );
}
