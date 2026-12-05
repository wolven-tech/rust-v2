//! Per-run token ceiling: pure logic and SSR renders of its states.

use dioxus::prelude::*;

use rv2_kit::components::per_run_token_ceiling::{
    Model, PerRunTokenCeiling, Run, average_tokens, bar_geometry, ceiling_for, chart_name,
    key_selection, legend_split, model_tones, over_budget_count, over_budget_text, percentile,
    readout_fraction, readout_index, usable_tokens, valid_runs,
};
use rv2_kit::components::series_trend_chart::{SeriesTone, compact_number};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn run(id: &str, tokens: f64, model: Option<&str>) -> Run {
    Run {
        id: id.to_string(),
        tokens,
        model: model.map(str::to_string),
        label: None,
    }
}

fn model(id: &str, name: &str, color: Option<SeriesTone>) -> Model {
    Model {
        id: id.to_string(),
        name: name.to_string(),
        color,
    }
}

fn three_runs() -> Vec<Run> {
    vec![
        run("triage-1", 120_000.0, Some("balanced")),
        run("triage-2", 180_000.0, Some("balanced")),
        run("triage-3", 300_000.0, Some("deep")),
    ]
}

fn two_models() -> Vec<Model> {
    vec![
        model("balanced", "Balanced tier", None),
        model("deep", "Deep tier", Some(SeriesTone::Series4)),
    ]
}

fn five_models() -> Vec<Model> {
    vec![
        model("a", "Alpha", None),
        model("b", "Bravo", None),
        model("c", "Charlie", None),
        model("d", "Delta", None),
        model("e", "Echo", None),
    ]
}

fn outlier_runs() -> Vec<Run> {
    let mut runs: Vec<Run> = [
        100_000.0, 110_000.0, 120_000.0, 105_000.0, 115_000.0, 95_000.0, 102_000.0, 108_000.0,
        118_000.0,
    ]
    .iter()
    .enumerate()
    .map(|(i, tokens)| run(&format!("steady-{i}"), *tokens, None))
    .collect();
    runs.push(run("runaway", 2_000_000.0, None));
    runs
}

fn forty_runs() -> Vec<Run> {
    (0..40)
        .map(|i| run(&format!("r{i}"), 100_000.0 + i as f64 * 1_000.0, None))
        .collect()
}

fn over_app() -> Element {
    rsx! {
        PerRunTokenCeiling { runs: three_runs(), limit: 250_000.0, models: two_models() }
    }
}

fn empty_app() -> Element {
    rsx! {
        PerRunTokenCeiling { runs: Vec::new(), limit: 250_000.0, models: two_models() }
    }
}

fn five_models_app() -> Element {
    rsx! {
        PerRunTokenCeiling { runs: three_runs(), limit: 250_000.0, models: five_models() }
    }
}

fn open_app() -> Element {
    rsx! {
        PerRunTokenCeiling {
            runs: three_runs(),
            limit: 250_000.0,
            models: two_models(),
            on_open: move |_| {},
        }
    }
}

fn unmodelled_app() -> Element {
    rsx! {
        PerRunTokenCeiling {
            runs: vec![run("solo", 90_000.0, None)],
            limit: 250_000.0,
            models: two_models(),
        }
    }
}

fn invalid_app() -> Element {
    let runs = vec![
        run("ok-1", 100_000.0, None),
        run("not-a-number", f64::NAN, None),
        run("negative", -4.0, None),
        run("ok-2", 140_000.0, None),
    ];
    rsx! {
        PerRunTokenCeiling { runs: runs, limit: 250_000.0, models: two_models() }
    }
}

fn outlier_app() -> Element {
    rsx! {
        PerRunTokenCeiling { runs: outlier_runs(), limit: 150_000.0, models: two_models() }
    }
}

fn scrolled_app() -> Element {
    rsx! {
        PerRunTokenCeiling { runs: forty_runs(), limit: 250_000.0, models: two_models() }
    }
}

#[test]
fn average_leads_and_overruns_are_counted_in_words() {
    let html = render(over_app);
    assert!(html.contains("200k"), "average of 120k, 180k, 300k is 200k");
    assert!(html.contains("avg / run"));
    assert!(html.contains("LIMIT 250k"));
    assert!(html.contains("1 over budget"));
    assert!(html.contains(
        "aria-label=\"Tokens per run, average 200k, 3 runs, 1 over the limit – arrow keys show each one\""
    ));
}

#[test]
fn only_the_run_over_the_limit_carries_the_over_budget_mark() {
    let html = render(over_app);
    assert_eq!(html.matches("class=\"kit-ceiling__run\"").count(), 3);
    assert_eq!(html.matches("class=\"kit-ceiling__over-mark\"").count(), 1);
}

#[test]
fn empty_state_reads_zero_and_keeps_the_limit_scale() {
    let html = render(empty_app);
    assert!(html.contains("none over budget"));
    assert!(html.contains("average 0, 0 runs, none over the limit"));
    assert!(!html.contains("class=\"kit-ceiling__run\""));
    assert!(html.contains("kit-ceiling__scale"));
    assert!(html.contains("250k"));
}

#[test]
fn legend_folds_more_than_four_models_into_a_count() {
    let html = render(five_models_app);
    assert!(html.contains("Alpha"));
    assert!(html.contains("Charlie"));
    assert!(!html.contains("Delta"));
    assert!(!html.contains("Echo"));
    assert!(html.contains("+2 more"));
}

#[test]
fn action_button_renders_only_when_a_handler_is_given() {
    assert!(!render(over_app).contains("kit-ceiling__action"));
    let html = render(open_app);
    assert!(html.contains("kit-ceiling__action"));
    assert!(html.contains("Open"));
}

#[test]
fn run_without_a_model_is_drawn_in_the_neutral_style() {
    let html = render(unmodelled_app);
    assert!(html.contains("data-tone=\"muted\""));
}

#[test]
fn non_finite_and_negative_runs_are_left_out_of_bars_and_average() {
    let html = render(invalid_app);
    assert!(html.contains("average 120k, 2 runs, none over the limit"));
    assert_eq!(html.matches("class=\"kit-ceiling__run\"").count(), 2);
}

#[test]
fn outlier_is_cut_with_a_break_mark_and_the_scale_ignores_it() {
    let html = render(outlier_app);
    assert_eq!(html.matches("class=\"kit-ceiling__break\"").count(), 1);
    assert!(html.contains("LIMIT 150k"));
    assert!(html.contains("1 over budget"));
}

#[test]
fn many_runs_mark_the_strip_as_scrolled_with_a_fading_leading_edge() {
    let html = render(scrolled_app);
    assert!(html.contains("data-scrolled=\"true\""));
    assert_eq!(html.matches("class=\"kit-ceiling__run\"").count(), 40);
}

#[test]
fn no_readout_renders_without_hover_selection_or_focus() {
    assert!(!render(over_app).contains("kit-ceiling__readout"));
}

#[test]
fn usable_tokens_rejects_non_finite_and_negative_values() {
    assert_eq!(usable_tokens(f64::NAN), None);
    assert_eq!(usable_tokens(f64::INFINITY), None);
    assert_eq!(usable_tokens(-1.0), None);
    assert_eq!(usable_tokens(0.0), Some(0.0));
}

#[test]
fn valid_runs_keep_order_and_drop_malformed_entries() {
    let runs = vec![
        run("a", 10.0, None),
        run("b", f64::NAN, None),
        run("c", -1.0, None),
        run("d", 30.0, None),
    ];
    let ids: Vec<String> = valid_runs(&runs).into_iter().map(|r| r.id).collect();
    assert_eq!(ids, vec!["a".to_string(), "d".to_string()]);
}

#[test]
fn average_is_zero_with_no_runs_and_the_mean_otherwise() {
    assert_eq!(average_tokens(&[]), 0.0);
    assert_eq!(average_tokens(&[120.0, 180.0, 300.0]), 200.0);
}

#[test]
fn a_run_exactly_at_the_limit_is_within_budget() {
    assert_eq!(over_budget_count(&[250_000.0, 250_001.0], 250_000.0), 1);
}

#[test]
fn over_budget_text_reads_none_then_counts() {
    assert_eq!(over_budget_text(0), "none over budget");
    assert_eq!(over_budget_text(1), "1 over budget");
    assert_eq!(over_budget_text(3), "3 over budget");
}

#[test]
fn chart_name_states_average_runs_and_overruns() {
    assert_eq!(
        chart_name("200k", 3, 1),
        "Tokens per run, average 200k, 3 runs, 1 over the limit – arrow keys show each one"
    );
    assert_eq!(
        chart_name("0", 1, 0),
        "Tokens per run, average 0, 1 run, none over the limit – arrow keys show each one"
    );
}

#[test]
fn percentile_uses_nearest_rank_and_ceiling_adds_headroom() {
    let tokens = [120_000.0, 180_000.0, 300_000.0];
    assert_eq!(percentile(&tokens, 0.9), 300_000.0);
    assert_eq!(percentile(&[], 0.9), 0.0);
    assert!((ceiling_for(&tokens, 250_000.0) - 345_000.0).abs() < 1e-6);
    assert!((ceiling_for(&[], 0.0) - 1.0).abs() < 1e-12);
}

#[test]
fn bar_over_the_limit_splits_at_the_limit_line() {
    let geometry = bar_geometry(300_000.0, 250_000.0, 345_000.0, 0.0);
    let (over_y, over_height) = geometry.over.expect("300k is over 250k");
    assert!(over_height > 0.0);
    assert!(
        over_y < geometry.body.0,
        "over part sits above the limit line"
    );
    assert!(!geometry.cut);
    assert!(
        bar_geometry(120_000.0, 250_000.0, 345_000.0, 0.0)
            .over
            .is_none()
    );
}

#[test]
fn bar_above_the_ceiling_is_cut() {
    let geometry = bar_geometry(2_000_000.0, 150_000.0, 172_500.0, 0.0);
    assert!(geometry.cut);
    assert!(geometry.over.is_some());
}

#[test]
fn readout_prefers_hover_then_selection_then_focus_on_latest() {
    assert_eq!(readout_index(Some(1), Some(3), true, 5), Some(1));
    assert_eq!(readout_index(None, Some(3), true, 5), Some(3));
    assert_eq!(readout_index(None, None, true, 5), Some(4));
    assert_eq!(readout_index(None, None, false, 5), None);
    assert_eq!(readout_index(None, None, true, 0), None);
}

#[test]
fn arrows_step_from_latest_and_home_end_jump_to_the_ends() {
    assert_eq!(key_selection(None, 5, &Key::ArrowLeft), Some(Some(3)));
    assert_eq!(key_selection(Some(3), 5, &Key::ArrowRight), Some(Some(4)));
    assert_eq!(key_selection(Some(4), 5, &Key::ArrowRight), Some(Some(4)));
    assert_eq!(key_selection(Some(2), 5, &Key::Home), Some(Some(0)));
    assert_eq!(key_selection(Some(2), 5, &Key::End), Some(Some(4)));
}

#[test]
fn escape_releases_selection_and_other_keys_do_nothing() {
    assert_eq!(key_selection(Some(2), 5, &Key::Escape), Some(None));
    assert_eq!(key_selection(Some(2), 5, &Key::Enter), None);
    assert_eq!(key_selection(None, 0, &Key::ArrowLeft), None);
}

#[test]
fn legend_shows_four_or_fewer_and_folds_the_rest() {
    assert_eq!(legend_split(0), (0, 0));
    assert_eq!(legend_split(4), (4, 0));
    assert_eq!(legend_split(5), (3, 2));
}

#[test]
fn models_without_a_colour_take_the_rotation_in_list_order() {
    let models = vec![
        model("a", "A", Some(SeriesTone::Ok)),
        model("b", "B", None),
        model("c", "C", None),
    ];
    assert_eq!(
        model_tones(&models),
        vec![SeriesTone::Ok, SeriesTone::Series1, SeriesTone::Series2]
    );

    let six: Vec<Model> = (0..6).map(|i| model(&i.to_string(), "M", None)).collect();
    assert_eq!(model_tones(&six)[5], SeriesTone::Series1);
}

#[test]
fn readout_anchor_stays_inside_the_card() {
    for (index, count) in [(0, 1), (2, 3), (0, 1000), (999, 1000), (25, 26)] {
        let fraction = readout_fraction(index, count);
        assert!(
            (0.2..=0.65).contains(&fraction),
            "{index}/{count} -> {fraction}"
        );
    }
}

#[test]
fn default_token_format_is_compact() {
    assert_eq!(compact_number(200_000.0), "200k");
    assert_eq!(compact_number(1_200_000.0), "1.2M");
}
