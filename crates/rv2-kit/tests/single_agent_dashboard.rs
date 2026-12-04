//! Single agent dashboard: the structure, state and accessibility checks as SSR renders, and the
//! pure logic behind them.

use dioxus::prelude::*;
use rv2_kit::blocks::single_agent_dashboard::{
    Endpoint, HourLatency, Interval, LatencyRange, ModelOption, RUN_STEP_MS, RunTransit, RunWindow,
    RunningRun, ScheduledRun, SingleAgentDashboard, StateTotal, Step, TimeRole, TimeSplit,
    TimeState, TokenBudget, TokenRun, ToolActivity, ToolDef, eta_remaining_ms, fit_start,
    format_count, format_duration_ms, format_tokens, hour_ticks, key_step, over_limit_count,
    progress_fraction, shift_start, snap_ms, span_pct, starts_in, step_point, utc_clock,
};

const MIN: u64 = 60_000;
const HOUR: u64 = 60 * MIN;
/// Midnight UTC, so `BASE + 8 * HOUR` reads as 08:00.
const BASE: u64 = 19_000 * 24 * HOUR;
/// The host clock in the fixtures: 08:00.
const CLOCK: u64 = BASE + 8 * HOUR;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn count(html: &str, needle: &str) -> usize {
    html.matches(needle).count()
}

/// The HTML from the window card's opening tag to the end of the block.
fn window_card(html: &str) -> &str {
    let at = html.find("data-card=\"window\"").expect("window card");
    &html[at..]
}

fn tool_activity(counts: Vec<Vec<u32>>, today_total: u64, window_total: u64) -> ToolActivity {
    ToolActivity {
        days: (1..=3).map(|d| format!("Day {d}")).collect(),
        tools: ["Search", "Fetch page"]
            .iter()
            .enumerate()
            .map(|(i, label)| ToolDef {
                id: format!("tool-{i}"),
                label: label.to_string(),
            })
            .collect(),
        counts,
        today_total,
        window_total,
        window_label: "14 days".into(),
        open_href: None,
        on_open: None,
    }
}

fn time_split(idle_only: bool) -> TimeSplit {
    let states = vec![
        TimeState {
            id: "work".into(),
            label: "Working".into(),
            role: TimeRole::Working,
        },
        TimeState {
            id: "tool".into(),
            label: "Tool calls".into(),
            role: TimeRole::Tool,
        },
        TimeState {
            id: "wait".into(),
            label: "Waiting".into(),
            role: TimeRole::Waiting,
        },
        TimeState {
            id: "idle".into(),
            label: "Idle".into(),
            role: TimeRole::Idle,
        },
    ];
    let day = if idle_only {
        vec![0, 0, 0, 8 * HOUR]
    } else {
        vec![4 * HOUR, HOUR, HOUR, 2 * HOUR]
    };
    let durations = vec![day.clone(), day.clone()];
    let total: u64 = day.iter().sum::<u64>() * 2;
    let totals = day
        .iter()
        .map(|ms| StateTotal {
            ms: ms * 2,
            share: if total == 0 {
                0.0
            } else {
                (ms * 2) as f64 / total as f64
            },
        })
        .collect();
    TimeSplit {
        days: vec!["Mon".into(), "Tue".into()],
        states,
        durations,
        totals,
        total,
        on_open: None,
    }
}

fn token_budget(limit: u64) -> TokenBudget {
    let run = |id: &str, tokens: u64, model: &str| TokenRun {
        id: id.into(),
        tokens,
        model_id: model.into(),
    };
    TokenBudget {
        runs: vec![
            run("r1", 120_000, "alpha"),
            run("r2", 300_000, "beta"),
            run("r3", 90_000, "alpha"),
        ],
        limit,
        average: 170_000,
        models: vec![
            ModelOption {
                id: "alpha".into(),
                label: "Model Alpha".into(),
            },
            ModelOption {
                id: "beta".into(),
                label: "Model Beta".into(),
            },
        ],
        on_open: None,
    }
}

fn latency() -> LatencyRange {
    LatencyRange {
        hours: (6..=22)
            .map(|h| HourLatency {
                label: format!("{h:02}"),
                median_s: 1.5,
                low_s: 0.9,
                high_s: 2.2,
            })
            .collect(),
        current_s: 2.0,
        stable_low_s: 0.7,
        stable_high_s: 2.0,
        on_open: None,
    }
}

fn transit(progress: Option<f64>, eta_ms: Option<u64>) -> RunTransit {
    RunTransit {
        from: Endpoint {
            name: "Legacy store".into(),
            system: "Postgres".into(),
            site: Some("eu-west-1".into()),
        },
        to: Endpoint {
            name: "Primary store".into(),
            system: "Supabase".into(),
            site: Some("eu-central-1".into()),
        },
        job_label: "Customer records move".into(),
        progress,
        eta_ms,
        started_at_ms: CLOCK - 2 * MIN,
        on_open: None,
    }
}

fn window(next: Option<ScheduledRun>, running: Option<RunningRun>, movable: bool) -> RunWindow {
    RunWindow {
        day_span: (BASE + 8 * HOUR, BASE + 12 * HOUR),
        allowed: vec![Interval {
            start_ms: BASE + 8 * HOUR,
            end_ms: BASE + 11 * HOUR + 30 * MIN,
        }],
        next_run: next,
        running_now: running,
        on_move: movable.then(|| EventHandler::new(|_: u64| {})),
        on_open: None,
    }
}

fn reindex() -> ScheduledRun {
    ScheduledRun {
        job_label: "Reindex search".into(),
        starts_at_ms: CLOCK + 17 * MIN,
        duration_ms: HOUR,
    }
}

fn full_app() -> Element {
    rsx! {
        SingleAgentDashboard {
            heading: Some("Triage Agent".to_string()),
            subheading: Some("This week".to_string()),
            clock_ms: CLOCK,
            tool_activity: tool_activity(vec![vec![4, 1], vec![0, 0], vec![7, 2]], 240, 1_800),
            time_split: time_split(false),
            token_budget: token_budget(250_000),
            latency_range: latency(),
            run_transit: transit(Some(0.45), Some(15 * MIN)),
            run_window: window(Some(reindex()), None, false),
        }
    }
}

fn partial_app() -> Element {
    rsx! {
        SingleAgentDashboard {
            heading: Some("Triage Agent".to_string()),
            clock_ms: CLOCK,
            tool_activity: tool_activity(vec![vec![4, 1]], 5, 5),
            time_split: time_split(false),
            token_budget: token_budget(250_000),
            run_transit: transit(Some(0.45), Some(15 * MIN)),
            run_window: window(Some(reindex()), None, false),
        }
    }
}

fn headless_app() -> Element {
    rsx! {
        SingleAgentDashboard {
            clock_ms: CLOCK,
            run_transit: transit(Some(0.45), Some(15 * MIN)),
        }
    }
}

fn no_over_app() -> Element {
    rsx! {
        SingleAgentDashboard {
            heading: Some("Triage Agent".to_string()),
            clock_ms: CLOCK,
            token_budget: token_budget(1_000_000),
        }
    }
}

fn idle_app() -> Element {
    rsx! {
        SingleAgentDashboard {
            heading: Some("Triage Agent".to_string()),
            clock_ms: CLOCK,
            tool_activity: tool_activity(vec![vec![0, 0], vec![0, 0], vec![0, 0]], 0, 0),
            time_split: time_split(true),
        }
    }
}

fn unstarted_transit_app() -> Element {
    rsx! {
        SingleAgentDashboard {
            clock_ms: CLOCK,
            run_transit: transit(None, None),
        }
    }
}

fn nothing_running_app() -> Element {
    rsx! {
        SingleAgentDashboard {
            clock_ms: CLOCK,
            run_window: window(None, None, false),
        }
    }
}

fn running_app() -> Element {
    rsx! {
        SingleAgentDashboard {
            clock_ms: CLOCK,
            run_window: window(
                Some(reindex()),
                Some(RunningRun {
                    job_label: "Reindex search".into(),
                    starts_at_ms: CLOCK - 10 * MIN,
                    duration_ms: HOUR,
                    started_at_ms: CLOCK - 10 * MIN,
                }),
                false,
            ),
        }
    }
}

fn movable_app() -> Element {
    rsx! {
        SingleAgentDashboard {
            clock_ms: CLOCK,
            run_window: window(Some(reindex()), None, true),
        }
    }
}

#[test]
fn full_block_places_six_cards_in_reading_order() {
    let html = render(full_app);
    let order = [
        "data-card=\"tools\"",
        "data-card=\"time\"",
        "data-card=\"tokens\"",
        "data-card=\"latency\"",
        "data-card=\"transit\"",
        "data-card=\"window\"",
    ];
    let positions: Vec<usize> = order
        .iter()
        .map(|needle| html.find(needle).expect("card present"))
        .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(html.contains("data-cards=\"6\""));
}

#[test]
fn each_card_shows_its_title_then_its_figures_then_its_open_control() {
    let html = render(full_app);
    for title in [
        "Tool calls",
        "Time split",
        "Token budget",
        "Latency",
        "Run transit",
        "Run window",
    ] {
        let at = html
            .find(&format!("<h3 class=\"kit-sad__card-title\">{title}</h3>"))
            .unwrap_or_else(|| panic!("title {title} missing"));
        let open = html[at..]
            .find(&format!("aria-label=\"Open {}\"", title.to_lowercase()))
            .unwrap_or_else(|| panic!("open control for {title} missing"));
        assert!(open > 0, "{title} open control must follow its title");
    }
}

#[test]
fn heading_names_the_region_and_subheading_is_shown() {
    let html = render(full_app);
    assert!(html.contains("aria-labelledby=\"kit-sad-"));
    assert!(html.contains(">Triage Agent</h2>"));
    assert!(html.contains("kit-sad__sub\">This week</p>"));
    assert!(!html.contains("aria-label=\"Agent overview\""));
}

#[test]
fn without_heading_the_region_keeps_the_agent_overview_name() {
    let html = render(headless_app);
    assert!(html.contains("aria-label=\"Agent overview\""));
    assert!(!html.contains("aria-labelledby"));
    assert!(!html.contains("kit-sad__title"));
}

#[test]
fn an_omitted_card_leaves_the_layout_and_the_rest_keep_their_order() {
    let html = render(partial_app);
    assert!(!html.contains("data-card=\"latency\""));
    assert!(html.contains("data-cards=\"5\""));
    let tokens = html.find("data-card=\"tokens\"").expect("tokens");
    let transit = html.find("data-card=\"transit\"").expect("transit");
    assert!(tokens < transit);
}

#[test]
fn a_lone_card_is_marked_so_css_can_span_the_row() {
    let html = render(headless_app);
    assert!(html.contains("data-cards=\"1\""));
    assert_eq!(count(&html, "data-card=\""), 1);
}

#[test]
fn token_runs_over_the_limit_are_marked_and_counted_in_words() {
    let html = render(full_app);
    assert_eq!(count(&html, "data-over=\"true\""), 1);
    assert!(html.contains("Over budget: 1 run above the 250k limit"));
    assert!(html.contains("LIMIT 250k"));
    assert!(html.contains(">170k<"));
}

#[test]
fn no_note_when_no_run_is_over_the_limit() {
    let html = render(no_over_app);
    assert!(!html.contains("Over budget"));
    assert!(!html.contains("data-over=\"true\""));
}

#[test]
fn unknown_progress_puts_the_marker_at_the_track_start() {
    let html = render(unstarted_transit_app);
    assert!(html.contains("left: 0.0%"));
    assert!(!html.contains("kit-sad__eta"));
    assert!(html.contains("Elapsed 2 min"));
}

#[test]
fn transit_shows_progress_and_eta_from_the_host_clock() {
    let html = render(full_app);
    assert!(html.contains("left: 45.0%"));
    assert!(html.contains("ETA 13 min"));
    assert!(html.contains("Postgres · eu-west-1"));
}

#[test]
fn run_window_with_nothing_running_has_no_tag_and_keeps_the_next_run_row() {
    let html = render(full_app);
    assert!(!html.contains("Running now"));
    assert!(html.contains("Reindex search"));
    assert!(html.contains("Starts in 17 min"));
}

#[test]
fn run_window_with_a_run_in_flight_shows_the_tag() {
    let html = render(running_app);
    assert!(html.contains("Running now"));
    assert!(html.contains("data-running=\"true\""));
}

#[test]
fn run_window_with_nothing_next_says_so() {
    let html = render(nothing_running_app);
    assert!(html.contains("No run scheduled in this span."));
}

#[test]
fn run_window_without_on_move_is_read_only() {
    let html = render(full_app);
    let card = window_card(&html);
    assert!(!card.contains("tabindex=\"0\""));
    assert!(!card.contains("data-movable"));
    assert!(!card.contains("role=\"button\""));
}

#[test]
fn run_window_with_on_move_exposes_the_run_as_a_movable_control() {
    let html = render(movable_app);
    let card = window_card(&html);
    assert!(card.contains("data-movable=\"true\""));
    assert!(card.contains("role=\"button\""));
    assert!(card.contains("tabindex=\"0\""));
}

#[test]
fn idle_agent_shows_zero_totals_and_an_empty_tool_grid() {
    let html = render(idle_app);
    assert_eq!(count(&html, "<span class=\"kit-sad__num\">0</span>"), 2);
    assert!(html.contains(">0 s<"));
    assert!(html.contains("role=\"grid\""));
}

#[test]
fn headline_figures_read_as_words_with_units() {
    let html = render(full_app);
    assert!(html.contains("1,800"));
    assert!(html.contains("calls over 14 days"));
    assert!(html.contains("NOW"));
}

#[test]
fn tool_grid_and_time_bars_are_focusable_stops() {
    let html = render(full_app);
    assert_eq!(count(&html, "role=\"grid\""), 1);
    assert!(count(&html, "tabindex=\"0\"") >= 3);
}

#[test]
fn tab_order_puts_the_chart_before_the_open_control_in_each_card() {
    let html = render(full_app);
    let tools = html.find("data-card=\"tools\"").expect("tools");
    let grid = html[tools..].find("role=\"grid\"").expect("grid") + tools;
    let open = html[tools..].find("kit-sad__open").expect("open") + tools;
    assert!(grid < open);
}

#[test]
fn card_titles_are_the_names_of_their_sections() {
    let html = render(full_app);
    assert_eq!(count(&html, "aria-label=\"Tool calls\""), 1);
    assert_eq!(count(&html, "aria-label=\"Run window\""), 1);
}

#[test]
fn stylesheet_uses_kit_tokens_and_respects_reduced_motion() {
    let css = include_str!("../assets/single-agent-dashboard.css");
    assert!(!css.contains('#'));
    assert!(css.contains("@container (min-width: 640px)"));
    assert!(css.contains("prefers-reduced-motion: reduce"));
}

#[test]
fn step_point_moves_one_point_and_clamps_at_the_ends() {
    assert_eq!(step_point(None, Step::Forward, 5), Some(0));
    assert_eq!(step_point(None, Step::Back, 5), Some(4));
    assert_eq!(step_point(Some(4), Step::Forward, 5), Some(4));
    assert_eq!(step_point(Some(0), Step::Back, 5), Some(0));
    assert_eq!(step_point(Some(2), Step::Forward, 5), Some(3));
    assert_eq!(step_point(Some(2), Step::First, 5), Some(0));
    assert_eq!(step_point(Some(2), Step::Last, 5), Some(4));
    assert_eq!(step_point(Some(2), Step::Release, 5), None);
    assert_eq!(step_point(Some(0), Step::Forward, 0), None);
}

#[test]
fn arrow_home_end_and_escape_map_to_steps() {
    assert_eq!(key_step(&Key::ArrowRight), Some(Step::Forward));
    assert_eq!(key_step(&Key::ArrowLeft), Some(Step::Back));
    assert_eq!(key_step(&Key::Home), Some(Step::First));
    assert_eq!(key_step(&Key::End), Some(Step::Last));
    assert_eq!(key_step(&Key::Escape), Some(Step::Release));
    assert_eq!(key_step(&Key::Enter), None);
}

#[test]
fn tokens_and_counts_format_with_grouping_and_units() {
    assert_eq!(format_tokens(950), "950");
    assert_eq!(format_tokens(250_000), "250k");
    assert_eq!(format_tokens(1_500), "1.5k");
    assert_eq!(format_tokens(1_300_000), "1.3M");
    assert_eq!(format_count(1_800), "1,800");
    assert_eq!(format_count(999), "999");
    assert_eq!(format_count(1_234_567), "1,234,567");
}

#[test]
fn durations_read_in_seconds_minutes_and_hours() {
    assert_eq!(format_duration_ms(45_000), "45 s");
    assert_eq!(format_duration_ms(13 * MIN), "13 min");
    assert_eq!(format_duration_ms(125 * MIN), "2 h 5 min");
    assert_eq!(format_duration_ms(120 * MIN), "2 h");
}

#[test]
fn starts_in_counts_down_to_due_now() {
    assert_eq!(starts_in(CLOCK + 17 * MIN, CLOCK), "Starts in 17 min");
    assert_eq!(starts_in(CLOCK, CLOCK), "Due now");
    assert_eq!(starts_in(CLOCK - MIN, CLOCK), "Due now");
}

#[test]
fn eta_counts_down_with_the_clock_and_stops_at_zero() {
    let started = CLOCK - 2 * MIN;
    assert_eq!(
        eta_remaining_ms(Some(15 * MIN), started, CLOCK),
        Some(13 * MIN)
    );
    assert_eq!(
        eta_remaining_ms(Some(15 * MIN), started, CLOCK + 5 * MIN),
        Some(8 * MIN)
    );
    assert_eq!(
        eta_remaining_ms(Some(15 * MIN), started, CLOCK + HOUR),
        Some(0)
    );
    assert_eq!(eta_remaining_ms(None, started, CLOCK), None);
}

#[test]
fn progress_is_clamped_and_unknown_is_the_start() {
    assert_eq!(progress_fraction(None), 0.0);
    assert_eq!(progress_fraction(Some(1.7)), 1.0);
    assert_eq!(progress_fraction(Some(-0.2)), 0.0);
    assert_eq!(progress_fraction(Some(f64::NAN)), 0.0);
    assert_eq!(progress_fraction(Some(0.45)), 0.45);
}

#[test]
fn over_limit_count_is_derived_from_the_runs() {
    let runs = token_budget(250_000).runs;
    assert_eq!(over_limit_count(&runs, 250_000), 1);
    assert_eq!(over_limit_count(&runs, 1_000_000), 0);
}

#[test]
fn span_positions_clamp_to_the_ruler() {
    let span = (BASE + 8 * HOUR, BASE + 12 * HOUR);
    assert_eq!(span_pct(span.0, span), 0.0);
    assert_eq!(span_pct(span.1, span), 100.0);
    assert_eq!(span_pct(BASE, span), 0.0);
    assert_eq!(span_pct(BASE + 10 * HOUR, span), 50.0);
    assert_eq!(span_pct(5, (9, 9)), 0.0);
}

#[test]
fn hour_ticks_are_whole_hours_inside_the_span() {
    let span = (BASE + 8 * HOUR, BASE + 12 * HOUR);
    assert_eq!(hour_ticks(span).len(), 5);
    let off = (BASE + 8 * HOUR + 30 * MIN, BASE + 10 * HOUR);
    assert_eq!(hour_ticks(off), vec![BASE + 9 * HOUR, BASE + 10 * HOUR]);
}

#[test]
fn ruler_snaps_drags_to_fifteen_minutes() {
    assert_eq!(snap_ms(BASE + 7 * MIN, RUN_STEP_MS), BASE);
    assert_eq!(snap_ms(BASE + 8 * MIN, RUN_STEP_MS), BASE + 15 * MIN);
}

#[test]
fn a_run_fits_only_inside_one_allowed_interval() {
    let allowed = [Interval {
        start_ms: BASE + 8 * HOUR,
        end_ms: BASE + 11 * HOUR + 30 * MIN,
    }];
    assert_eq!(
        fit_start(BASE + 8 * HOUR, HOUR, &allowed),
        Some(BASE + 8 * HOUR)
    );
    assert_eq!(fit_start(BASE + 11 * HOUR, HOUR, &allowed), None);
    assert_eq!(fit_start(BASE + 7 * HOUR, HOUR, &allowed), None);
}

#[test]
fn keyboard_moves_a_run_one_step_within_the_allowed_interval() {
    let allowed = [Interval {
        start_ms: BASE + 8 * HOUR,
        end_ms: BASE + 11 * HOUR + 30 * MIN,
    }];
    assert_eq!(
        shift_start(BASE + 8 * HOUR, HOUR, &allowed, true),
        Some(BASE + 8 * HOUR + 15 * MIN)
    );
    assert_eq!(shift_start(BASE + 8 * HOUR, HOUR, &allowed, false), None);
    assert_eq!(
        shift_start(BASE + 10 * HOUR + 30 * MIN, HOUR, &allowed, true),
        None
    );
}

#[test]
fn clock_labels_print_utc_hours_and_minutes() {
    assert_eq!(utc_clock(CLOCK), "08:00");
    assert_eq!(utc_clock(CLOCK + 5 * MIN), "08:05");
}
