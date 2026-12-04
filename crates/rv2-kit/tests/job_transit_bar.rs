//! Job transit bar: SSR renders of each state and the pure logic behind them.

use dioxus::prelude::*;
use rv2_kit::components::job_transit_bar::{
    Agent, Endpoint, JobStatus, JobTransitBar, accessible_name, agent_tone, clamp_progress,
    clock_text, fill_fraction, percent, pill_text, spoken_duration, time_phrase,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn origin() -> Endpoint {
    Endpoint {
        code: "Warehouse".into(),
        label: Some("eu-west-2".into()),
    }
}

fn target() -> Endpoint {
    Endpoint {
        code: "Archive bucket".into(),
        label: Some("cold tier".into()),
    }
}

fn exporter() -> Agent {
    Agent {
        id: "exporter".into(),
        name: "Exporter".into(),
    }
}

fn running_quarter() -> Element {
    rsx! {
        JobTransitBar {
            from: origin(),
            to: target(),
            progress: 0.25,
            status: JobStatus::Running,
            eta_ms: Some(412_000.0),
            agent: exporter(),
            action_label: Some("Open".to_string()),
            on_action: Some(EventHandler::new(|_| {})),
        }
    }
}

fn running_titled_no_action() -> Element {
    rsx! {
        JobTransitBar {
            from: origin(),
            to: target(),
            progress: 0.4,
            status: JobStatus::Running,
            eta_ms: Some(570_000.0),
            took_ms: None,
            agent: exporter(),
            title: "Nightly export",
        }
    }
}

fn done_full() -> Element {
    rsx! {
        JobTransitBar {
            from: origin(),
            to: target(),
            progress: 0.3,
            status: JobStatus::Done,
            eta_ms: None,
            took_ms: Some(754_000.0),
            agent: exporter(),
        }
    }
}

fn failed_keeps_progress() -> Element {
    rsx! {
        JobTransitBar {
            from: origin(),
            to: target(),
            progress: 0.6,
            status: JobStatus::Failed,
            eta_ms: Some(120_000.0),
            agent: exporter(),
        }
    }
}

fn paused_holds() -> Element {
    rsx! {
        JobTransitBar {
            from: origin(),
            to: target(),
            progress: 0.5,
            status: JobStatus::Paused,
            eta_ms: Some(120_000.0),
            agent: exporter(),
        }
    }
}

fn zero_progress() -> Element {
    rsx! {
        JobTransitBar {
            from: origin(),
            to: target(),
            progress: 0.0,
            status: JobStatus::Running,
            agent: exporter(),
        }
    }
}

fn over_one() -> Element {
    rsx! {
        JobTransitBar { from: origin(), to: target(), progress: 1.4, status: JobStatus::Paused, agent: exporter() }
    }
}

fn under_zero() -> Element {
    rsx! {
        JobTransitBar { from: origin(), to: target(), progress: -0.3, status: JobStatus::Paused, agent: exporter() }
    }
}

fn not_a_number() -> Element {
    rsx! {
        JobTransitBar { from: origin(), to: target(), progress: f64::NAN, status: JobStatus::Paused, agent: exporter() }
    }
}

fn long_origin() -> Element {
    rsx! {
        JobTransitBar {
            from: Endpoint {
                code: "Regional finance ledger, long-term cold archive".into(),
                label: None,
            },
            to: target(),
            progress: 0.5,
            status: JobStatus::Paused,
            eta_ms: Some(3_723_000.0),
            agent: exporter(),
        }
    }
}

#[test]
fn running_renders_fill_sweep_eta_and_named_indicator() {
    let html = render(running_quarter);
    assert!(html.contains("data-status=\"running\""));
    assert!(html.contains("aria-valuenow=\"25\""));
    assert!(html.contains("width: 25.00%"));
    assert!(html.contains("left: 25.00%"));
    assert!(html.contains("kit-jtb__sweep"));
    assert!(html.contains(">6:52<"));
    assert!(html.contains(
        "aria-label=\"Exporter carrying Warehouse to Archive bucket, 25%, 6 minutes 52 seconds left\""
    ));
}

#[test]
fn running_shows_the_open_button_by_default() {
    let html = render(running_quarter);
    assert!(html.contains("kit-jtb__action"));
    assert!(html.contains(">Open<"));
}

#[test]
fn no_handler_means_no_button_and_title_defaults_to_job_progress() {
    let html = render(running_titled_no_action);
    assert!(!html.contains("kit-jtb__action"));
    assert!(html.contains(">Nightly export<"));
    assert!(render(running_quarter).contains(">Job progress<"));
}

#[test]
fn done_fills_track_and_shows_took_time_without_sweep() {
    let html = render(done_full);
    assert!(html.contains("data-status=\"done\""));
    assert!(html.contains("width: 100.00%"));
    assert!(html.contains("aria-valuenow=\"100\""));
    assert!(!html.contains("kit-jtb__sweep"));
    assert!(html.contains(">12:34<"));
    assert!(html.contains("took 12 minutes 34 seconds"));
}

#[test]
fn failed_shows_word_not_a_time_and_no_sweep() {
    let html = render(failed_keeps_progress);
    assert!(html.contains("data-status=\"failed\""));
    assert!(html.contains("aria-valuenow=\"60\""));
    assert!(html.contains(">Failed<"));
    assert!(!html.contains(">2:00<"));
    assert!(!html.contains("kit-jtb__sweep"));
    assert!(html.contains(", Failed\""));
}

#[test]
fn paused_holds_fill_and_keeps_last_eta_without_sweep() {
    let html = render(paused_holds);
    assert!(html.contains("data-status=\"paused\""));
    assert!(html.contains("width: 50.00%"));
    assert!(html.contains(">2:00<"));
    assert!(!html.contains("kit-jtb__sweep"));
    assert!(html.contains("50%, 2 minutes left\""));
}

#[test]
fn zero_progress_puts_the_mark_at_the_leading_edge() {
    let html = render(zero_progress);
    assert!(html.contains("width: 0.00%"));
    assert!(html.contains("left: 0.00%"));
    assert!(html.contains(">Running<"));
}

#[test]
fn out_of_range_progress_is_clamped_or_zeroed() {
    assert!(render(over_one).contains("aria-valuenow=\"100\""));
    assert!(render(under_zero).contains("aria-valuenow=\"0\""));
    assert!(render(not_a_number).contains("aria-valuenow=\"0\""));
}

#[test]
fn long_endpoint_keeps_full_text_on_hover_and_pill_is_whole() {
    let html = render(long_origin);
    assert!(html.contains("title=\"Regional finance ledger, long-term cold archive\""));
    assert!(html.contains(">1:02:03<"));
}

#[test]
fn clamp_progress_maps_non_finite_and_out_of_range() {
    assert_eq!(clamp_progress(1.4), 1.0);
    assert_eq!(clamp_progress(-0.3), 0.0);
    assert_eq!(clamp_progress(f64::NAN), 0.0);
    assert_eq!(clamp_progress(f64::INFINITY), 0.0);
    assert_eq!(clamp_progress(0.25), 0.25);
}

#[test]
fn done_fill_ignores_progress_and_failed_keeps_it() {
    assert_eq!(fill_fraction(0.3, JobStatus::Done), 1.0);
    assert_eq!(fill_fraction(0.6, JobStatus::Failed), 0.6);
    assert_eq!(percent(0.46), 46);
}

#[test]
fn clock_text_counts_minutes_and_seconds_and_rounds_up() {
    assert_eq!(clock_text(Some(412_000.0)).as_deref(), Some("6:52"));
    assert_eq!(clock_text(Some(0.0)).as_deref(), Some("0:00"));
    assert_eq!(clock_text(Some(1_500.0)).as_deref(), Some("0:02"));
    assert_eq!(clock_text(Some(3_723_000.0)).as_deref(), Some("1:02:03"));
    assert_eq!(clock_text(Some(-5.0)).as_deref(), Some("0:00"));
    assert_eq!(clock_text(Some(f64::NAN)), None);
    assert_eq!(clock_text(None), None);
}

#[test]
fn spoken_duration_uses_singular_and_plural_units() {
    assert_eq!(spoken_duration(570_000.0), "9 minutes 30 seconds");
    assert_eq!(spoken_duration(60_000.0), "1 minute");
    assert_eq!(spoken_duration(1_000.0), "1 second");
    assert_eq!(spoken_duration(0.0), "0 seconds");
}

#[test]
fn pill_text_follows_status() {
    assert_eq!(pill_text(JobStatus::Running, Some(570_000.0), None), "9:30");
    assert_eq!(pill_text(JobStatus::Running, None, None), "Running");
    assert_eq!(pill_text(JobStatus::Paused, Some(120_000.0), None), "2:00");
    assert_eq!(
        pill_text(JobStatus::Done, Some(1.0), Some(754_000.0)),
        "12:34"
    );
    assert_eq!(pill_text(JobStatus::Done, None, None), "Done");
    assert_eq!(
        pill_text(JobStatus::Failed, Some(120_000.0), Some(1.0)),
        "Failed"
    );
}

#[test]
fn time_phrase_is_absent_for_failed_and_words_the_figure_otherwise() {
    assert_eq!(time_phrase(JobStatus::Failed, Some(5.0), None), None);
    assert_eq!(
        time_phrase(JobStatus::Done, None, Some(754_000.0)).as_deref(),
        Some("took 12 minutes 34 seconds")
    );
    assert_eq!(time_phrase(JobStatus::Running, None, None), None);
}

#[test]
fn accessible_name_states_agent_route_percent_and_phrase() {
    let name = accessible_name(
        &exporter(),
        &origin(),
        &target(),
        40,
        JobStatus::Running,
        Some(570_000.0),
        None,
    );
    assert_eq!(
        name,
        "Exporter carrying Warehouse to Archive bucket, 40%, 9 minutes 30 seconds left"
    );
    let failed = accessible_name(
        &exporter(),
        &origin(),
        &target(),
        60,
        JobStatus::Failed,
        None,
        None,
    );
    assert_eq!(
        failed,
        "Exporter carrying Warehouse to Archive bucket, 60%, Failed"
    );
}

#[test]
fn agent_tone_is_stable_and_in_the_identity_range() {
    for id in ["exporter", "scout", "", "writer-7"] {
        let tone = agent_tone(id);
        assert!((1..=6).contains(&tone));
        assert_eq!(tone, agent_tone(id));
    }
}
