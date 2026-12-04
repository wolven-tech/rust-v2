use dioxus::prelude::*;
use rv2_kit::screens::model_usage_analytics::{
    ChangeUnit, Day, DayTokens, Earlier, LineColor, Model, ModelFeed, ModelUsageAnalytics, Period,
    ProjectOption, Setup, apply_draft, axis_marks, can_toggle, chart_days, delta, drawn_lines,
    earlier_headline, headline, most_used, parse_iso, percent_change, point_change, relative_time,
    toggle_line,
};

const NOW: u64 = 1_764_763_200_000;

fn today() -> Day {
    Day::new(2026, 12, 3).unwrap_or(Day::NONE)
}

fn model(name: &str, runs: f64, tokens: f64, color: LineColor, rate: f64) -> Model {
    let days = 14;
    let end = today();
    Model {
        name: name.into(),
        maker: "Lumen".into(),
        logo: None,
        line_color: color,
        runs,
        tokens,
        cost: runs / 4.0,
        success_rate: rate,
        last_used_at: NOW - 120_000,
        series: chart_days(end, days)
            .into_iter()
            .map(|day| DayTokens {
                day,
                tokens: tokens / days as f64,
            })
            .collect(),
        previous: Some(Earlier {
            runs: runs / 1.08,
            tokens: tokens / 1.08,
            success_rate: Some(rate - 0.02),
        }),
    }
}

fn sample_models() -> Vec<Model> {
    vec![
        model(
            "Atlas Large",
            3_000.0,
            17_500_000.0,
            LineColor::Series1,
            0.96,
        ),
        model(
            "Atlas Compact",
            2_000.0,
            9_000_000.0,
            LineColor::Series2,
            0.95,
        ),
        model("Vega Pro", 1_000.0, 7_200_000.0, LineColor::Series3, 0.93),
    ]
}

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn count(html: &str, needle: &str) -> usize {
    html.matches(needle).count()
}

fn loaded_app() -> Element {
    rsx! {
        ModelUsageAnalytics {
            models: ModelFeed::Fixed(sample_models()),
            today: today(),
            clock_ms: Some(NOW),
            setup: Some(Setup { done: 3, total: 5 }),
            shared_folders: 2u32,
            projects: vec![
                ProjectOption { name: "Helpdesk Assist".into(), sub: Some("Support replies".into()) },
                ProjectOption { name: "Ops Digest".into(), sub: None },
            ],
        }
    }
}

fn loading_app() -> Element {
    rsx! {
        ModelUsageAnalytics {
            models: ModelFeed::Fixed(Vec::new()),
            today: today(),
            clock_ms: Some(NOW),
            loading: true,
        }
    }
}

fn empty_app() -> Element {
    rsx! {
        ModelUsageAnalytics {
            models: ModelFeed::Fixed(Vec::new()),
            today: today(),
            clock_ms: Some(NOW),
            empty: true,
        }
    }
}

#[test]
fn loaded_page_shows_tabs_legend_rows_and_period() {
    let html = render(loaded_app);
    assert!(html.contains("Helpdesk Assist"));
    assert!(html.contains("Tokens by model"));
    assert!(html.contains("Last 14 days"));
    assert!(html.contains("aria-busy=\"false\""));
    assert_eq!(count(&html, "data-line=\"series-"), 3 + 3);
    assert_eq!(count(&html, "aria-pressed=\"true\""), 3);
    assert_eq!(count(&html, "class=\"kit-mua__row\""), 3);
    assert!(html.contains("Atlas Large by Lumen"));
    assert!(html.contains("last used 2 mins ago."));
    assert!(html.contains("aria-current=\"page\""));
}

#[test]
fn loaded_page_marks_the_most_used_model_in_the_strip() {
    let html = render(loaded_app);
    assert!(html.contains("Most used model"));
    assert!(html.contains("Atlas Large"));
}

#[test]
fn loaded_page_announces_the_row_figures_in_words() {
    let html = render(loaded_app);
    assert!(html.contains("up 8 percent against the prior period"));
    assert!(html.contains("96% success"));
}

#[test]
fn loading_page_keeps_strip_and_marks_regions_busy() {
    let html = render(loading_app);
    assert!(html.contains("aria-busy=\"true\""));
    assert!(html.contains("kit-mua__ph"));
    assert!(html.contains("Agent runs"));
    assert!(html.contains("Last 14 days"));
    assert!(!html.contains("No model has been used"));
}

#[test]
fn empty_page_shows_dashes_note_and_no_rows() {
    let html = render(empty_app);
    assert!(html.contains("No runs have happened yet in this period."));
    assert!(html.contains("No model has been used in this period yet."));
    assert!(html.contains("No runs yet"));
    assert_eq!(count(&html, "class=\"kit-mua__row\""), 0);
    assert!(html.contains("–"));
}

#[test]
fn headline_sums_and_weights_success_by_runs() {
    let totals = headline(&sample_models());
    assert_eq!(totals.runs, 6_000.0);
    assert_eq!(totals.tokens, 33_700_000.0);
    assert!((totals.success_rate - (2880.0 + 1900.0 + 930.0) / 6000.0).abs() < 1e-9);
}

#[test]
fn earlier_headline_needs_every_model_to_carry_a_prior_period() {
    let mut models = sample_models();
    assert!(earlier_headline(&models).is_some());
    models[1].previous = None;
    assert!(earlier_headline(&models).is_none());
    assert!(earlier_headline(&[]).is_none());
}

#[test]
fn earlier_headline_drops_success_when_one_model_lacks_a_rate() {
    let mut models = sample_models();
    models[0].previous = Some(Earlier {
        runs: 10.0,
        tokens: 10.0,
        success_rate: None,
    });
    assert_eq!(
        earlier_headline(&models).map(|e| e.success_rate),
        Some(None)
    );
}

#[test]
fn percent_change_is_none_without_a_base() {
    assert_eq!(percent_change(12.0, 0.0), None);
    assert!((percent_change(108.0, 100.0).unwrap_or(0.0) - 8.0).abs() < 1e-9);
    assert!((point_change(0.94, 0.92) - 2.0).abs() < 1e-9);
}

#[test]
fn delta_reads_direction_and_unit_in_words() {
    let up = delta(Some(8.0), ChangeUnit::Percent).unwrap_or_else(|| unreachable!());
    assert_eq!(up.sign, "up");
    assert_eq!(up.visible, "▲ 8%");
    assert_eq!(up.words, "up 8 percent against the prior period");

    let points = delta(Some(-1.0), ChangeUnit::Points).unwrap_or_else(|| unreachable!());
    assert_eq!(points.sign, "down");
    assert_eq!(points.words, "down 1 point against the prior period");

    let flat = delta(Some(0.2), ChangeUnit::Percent).unwrap_or_else(|| unreachable!());
    assert_eq!(flat.sign, "flat");
    assert_eq!(flat.words, "no change against the prior period");

    assert_eq!(delta(None, ChangeUnit::Percent), None);
    assert_eq!(delta(Some(f64::NAN), ChangeUnit::Points), None);
}

#[test]
fn most_used_is_the_largest_token_total_and_first_on_a_tie() {
    let models = sample_models();
    assert_eq!(most_used(&models), Some(0));
    let mut tied = sample_models();
    tied[1].tokens = tied[0].tokens;
    assert_eq!(most_used(&tied), Some(0));
    assert_eq!(most_used(&[]), None);
}

#[test]
fn last_shown_line_cannot_be_hidden() {
    let mut flags = vec![false, true];
    assert!(!toggle_line(&mut flags, 0));
    assert_eq!(flags, vec![false, true]);
    assert!(toggle_line(&mut flags, 1));
    assert_eq!(flags, vec![false, false]);
    assert!(toggle_line(&mut flags, 0));
    assert_eq!(flags, vec![true, false]);
    assert!(!can_toggle(&[false], 0));
    assert!(can_toggle(&[true, false], 0));
}

#[test]
fn drawn_lines_follow_legend_and_row_isolation() {
    assert_eq!(
        drawn_lines(&[false, true, false], None),
        vec![true, false, true]
    );
    assert_eq!(
        drawn_lines(&[false, true, false], Some(2)),
        vec![false, false, true]
    );
    assert_eq!(drawn_lines(&[false, false], Some(0)), vec![true, false]);
}

#[test]
fn relative_time_reads_minutes_hours_and_yesterday() {
    assert_eq!(relative_time(NOW, NOW), "Just now");
    assert_eq!(relative_time(NOW - 120_000, NOW), "2 mins ago");
    assert_eq!(relative_time(NOW - 3_600_000, NOW), "1 hour ago");
    assert_eq!(relative_time(NOW - 26 * 3_600_000, NOW), "Yesterday");
    assert_eq!(relative_time(NOW - 5 * 86_400_000, NOW), "5 days ago");
    assert_eq!(relative_time(NOW + 1_000, NOW), "Just now");
}

#[test]
fn chart_days_end_on_the_period_end_and_axis_says_today() {
    let days = chart_days(Day::new(2026, 12, 3).unwrap_or(Day::NONE), 3);
    let shown: Vec<String> = days.iter().map(|d| d.iso()).collect();
    assert_eq!(shown, vec!["2026-12-01", "2026-12-02", "2026-12-03"]);

    let fortnight = chart_days(today(), 14);
    let marks = axis_marks(&fortnight, "Today");
    assert_eq!(
        marks,
        vec![
            (0, "Nov 20".to_string()),
            (7, "Nov 27".to_string()),
            (13, "Today".to_string()),
        ]
    );
}

#[test]
fn custom_range_applies_only_when_both_dates_parse() {
    assert_eq!(apply_draft("2026-11-01", ""), None);
    assert_eq!(apply_draft("", "2026-11-20"), None);
    assert_eq!(apply_draft("2026-11-01", "not a date"), None);
    let applied = apply_draft("2026-11-20", "2026-11-01");
    assert_eq!(
        applied,
        Some(Period::Custom {
            from: Day::new(2026, 11, 1).unwrap_or(Day::NONE),
            to: Day::new(2026, 11, 20).unwrap_or(Day::NONE),
        })
    );
    let days = applied.map_or(0, Period::days);
    assert_eq!(days, 20);
}

#[test]
fn parse_iso_rejects_malformed_and_impossible_dates() {
    assert_eq!(parse_iso("2026-02-29"), None);
    assert_eq!(parse_iso("2026-12-03-01"), None);
    assert_eq!(parse_iso("2026-12"), None);
    assert_eq!(parse_iso("2026-12-03"), Day::new(2026, 12, 3));
}

#[test]
fn preset_periods_count_their_days() {
    assert_eq!(Period::Last7.days(), 7);
    assert_eq!(Period::Last14.days(), 14);
    assert_eq!(Period::Last30.days(), 30);
    assert_eq!(Period::Last30.end(today()), today());
}
