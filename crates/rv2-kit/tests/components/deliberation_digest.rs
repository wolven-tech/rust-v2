use crate::common::{count, render};
use crate::{close, step};
use dioxus::prelude::*;
use rv2_kit::components::deliberation_digest::{
    DeliberationDigest, DigestModel, DigestStep, Effort, Emphasis, Focus, KindSpec, builtin_kinds,
    format_count, format_duration, header_text, is_related, kind_totals, merged_kinds,
    segment_widths, total_time,
};
use std::collections::BTreeMap;

#[test]
fn finished_digest_widths_are_proportional_to_step_time() {
    let steps = vec![step("a", "search", Some(1.0)), step("b", "read", Some(3.0))];
    let (widths, remainder) = segment_widths(&steps, None);
    assert!((widths[0] - 25.0).abs() < 1e-9);
    assert!((widths[1] - 75.0).abs() < 1e-9);
    assert_eq!(remainder, 0.0);
}

#[test]
fn expected_time_beyond_elapsed_adds_a_remainder_segment() {
    let steps = vec![step("a", "search", Some(2.0)), step("b", "write", None)];
    let (_, remainder) = segment_widths(&steps, Some(4.0));
    assert!((remainder - 50.0).abs() < 1e-9);
}

#[test]
fn kinds_are_listed_in_order_of_first_appearance() {
    let steps = vec![
        step("a", "search", Some(1.0)),
        step("b", "read", Some(1.0)),
        step("c", "search", Some(1.0)),
        step("d", "reason", Some(1.0)),
    ];
    let table = merged_kinds(&BTreeMap::new());
    let keys: Vec<String> = kind_totals(&steps, &table)
        .into_iter()
        .map(|k| k.key)
        .collect();
    assert_eq!(keys, vec!["search", "read", "reason"]);
}

#[test]
fn step_without_a_time_counts_as_zero_in_the_total() {
    let steps = vec![step("a", "search", Some(2.0)), step("b", "read", None)];
    assert!((total_time(&steps) - 2.0).abs() < 1e-9);
}

fn at_rest_model(id: &str, name: &str, role: &str, effort: Effort, secs: f64) -> DigestModel {
    DigestModel {
        model_id: id.into(),
        display_name: name.into(),
        logo: None,
        role_label: role.into(),
        effort_level: effort,
        time_taken: secs,
        provider_name: "Northwind".into(),
        token_counts: None,
        spend: None,
        selection_note: None,
    }
}

fn at_rest_kinds() -> BTreeMap<String, KindSpec> {
    let kind = |label: &str| KindSpec {
        kind_label: label.into(),
        kind_emphasis: Emphasis::Normal,
        kind_mark: None,
    };
    BTreeMap::from([
        ("lookup".to_string(), kind("Lookup")),
        ("compare".to_string(), kind("Compare")),
        ("verify".to_string(), kind("Verify")),
    ])
}

fn at_rest_steps() -> Vec<DigestStep> {
    vec![
        step("s1", "lookup", Some(4.0)),
        step("s2", "lookup", Some(3.0)),
        step("s3", "compare", Some(2.0)),
        step("s4", "compare", Some(2.0)),
        step("s5", "verify", Some(1.0)),
        step("s6", "verify", None),
    ]
}

fn at_rest_digest() -> Element {
    rsx! {
        DeliberationDigest {
            step_list: at_rest_steps(),
            model_list: vec![
                at_rest_model("m1", "Quill", "Retrieval", Effort::High, 4.0),
                at_rest_model("m2", "Harbor", "Critique", Effort::Low, 1.0),
                at_rest_model("m3", "Lumen", "Drafting", Effort::Max, 3.0),
            ],
            total_source_count: Some(9),
            is_reasoning: true,
            expected_time: Some(14.0),
            kind_table: at_rest_kinds(),
        }
    }
}

#[test]
fn running_digest_at_rest_reads_working_with_a_remainder_segment() {
    let html = render(at_rest_digest);
    assert!(html.contains("Working"));
    assert!(html.contains("kit-digest__pulse"));
    assert_eq!(count(&html, "is-remainder"), 1);
}

#[test]
fn kinds_legend_at_rest_is_one_row_of_three_in_first_appearance_order() {
    let html = render(at_rest_digest);
    assert_eq!(count(&html, "class=\"kit-digest__kind\""), 3);
    let lookup = html.find("Lookup").unwrap();
    let compare = html.find("Compare").unwrap();
    let verify = html.find("Verify").unwrap();
    assert!(lookup < compare && compare < verify);
    assert!(html.contains(">7 seconds<"));
    assert!(html.contains(">4 seconds<"));
    assert!(html.contains(">1 second<"));
}

#[test]
fn model_lines_at_rest_show_three_effort_levels_and_no_open_detail() {
    let html = render(at_rest_digest);
    assert_eq!(count(&html, "class=\"kit-digest__model-row\""), 3);
    assert_eq!(count(&html, "class=\"kit-digest__bar-lit\""), 3 + 1 + 4);
    assert_eq!(count(&html, "class=\"kit-digest__detail\""), 0);
    assert!(html.contains("kit-digest__slot"));
}

#[test]
fn disclosures_at_rest_are_closed_and_labelled_with_counts() {
    let html = render(at_rest_digest);
    assert!(html.contains("References (9)"));
    assert!(html.contains("Step log (6)"));
    assert_eq!(count(&html, "class=\"kit-digest__toggle\""), 2);
    assert_eq!(count(&html, "class=\"kit-digest__sources\""), 0);
    assert_eq!(count(&html, "class=\"kit-digest__step\""), 0);
}

#[test]
fn opened_step_log_lists_six_rows_with_the_running_row_untimed() {
    fn app() -> Element {
        rsx! {
            DeliberationDigest {
                step_list: at_rest_steps(),
                kind_table: at_rest_kinds(),
                start_open: true,
            }
        }
    }
    let html = render(app);
    assert_eq!(count(&html, "class=\"kit-digest__step\""), 6);
    assert!(html.contains(">running<"));
}

#[test]
fn finished_digest_header_takes_the_total_form_and_drops_the_live_indicator() {
    fn app() -> Element {
        rsx! {
            DeliberationDigest {
                step_list: at_rest_steps(),
                kind_table: at_rest_kinds(),
                is_reasoning: false,
            }
        }
    }
    let html = render(app);
    assert!(html.contains("Took 12 seconds across 6 steps"));
    assert_eq!(count(&html, "kit-digest__pulse"), 0);
}

fn dstep(id: &str, kind: &str, secs: Option<f64>) -> DigestStep {
    DigestStep {
        step_id: id.to_string(),
        kind_key: kind.to_string(),
        step_label: id.to_string(),
        elapsed_time: secs,
        is_running: secs.is_none(),
        model_id: None,
    }
}

#[test]
fn digest_segments_are_proportional_and_bad_times_count_zero() {
    let steps = vec![
        dstep("a", "read", Some(2.0)),
        dstep("b", "write", Some(f64::NAN)),
        dstep("c", "tool", Some(-4.0)),
        dstep("d", "check", Some(6.0)),
    ];
    assert!(close(total_time(&steps), 8.0));
    let (widths, remainder) = segment_widths(&steps, None);
    assert!(close(widths[0], 25.0));
    assert!(close(widths[3], 75.0));
    assert!(close(remainder, 0.0));
}

#[test]
fn digest_header_reads_working_then_took_summary() {
    assert_eq!(header_text(true, 0.0, 0), "Working");
    assert_eq!(
        header_text(false, 11.0, 6),
        "Took 11 seconds across 6 steps"
    );
    assert_eq!(format_duration(60.0), "1 minute");
}

#[test]
fn digest_kind_totals_keep_first_appearance_and_unknown_uses_key() {
    let table = merged_kinds(&BTreeMap::new());
    assert!(table.contains_key("reasoning") && builtin_kinds().contains_key("read"));
    let steps = vec![
        dstep("a", "zebra", Some(1.0)),
        dstep("b", "read", Some(2.0)),
        dstep("c", "zebra", Some(3.0)),
    ];
    let totals = kind_totals(&steps, &table);
    assert_eq!(totals[0].key, "zebra");
    assert_eq!(totals[0].label, "zebra");
    assert!(close(totals[0].total, 4.0));
    assert_eq!(totals[0].count, 2);
}

#[test]
fn digest_focus_highlights_matching_steps_only() {
    let step = dstep("a", "read", Some(1.0));
    assert!(is_related(&step, &Focus::Kind("read".into())));
    assert!(!is_related(&step, &Focus::Kind("write".into())));
    assert_eq!(format_count(1234), "1,234");
    assert_eq!(format_count(12_400), "12.4k");
    assert_eq!(Effort::High.bars(), 3);
}

#[test]
fn digest_renders_working_header_while_running() {
    fn app() -> Element {
        rsx! { DeliberationDigest { step_list: vec![], is_reasoning: true } }
    }
    assert!(render(app).contains("Working"));
}
