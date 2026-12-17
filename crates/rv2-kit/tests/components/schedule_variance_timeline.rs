use crate::close;
use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::schedule_variance_timeline::{
    PlanStep, ScheduleVarianceTimeline, StepState, links_for, plan, project, signed_time,
    tick_step, variance_words,
};

#[test]
fn running_step_variance_is_projected_finish_against_plan() {
    let step = |start: Option<f64>| PlanStep {
        step_key: "s".into(),
        step_label: "Step".into(),
        planned_span: 10.0,
        waits_for: vec![],
        actual_start: start,
        actual_end: None,
        step_mark: None,
    };
    let early = project(&[step(Some(0.0))], 3.0);
    assert_eq!(early[0].state, StepState::Running);
    assert!(close(early[0].variance, 0.0), "{}", early[0].variance);
    let late = project(&[step(Some(0.0))], 12.0);
    assert!(close(late[0].variance, 2.0), "{}", late[0].variance);
}

fn pstep(key: &str, span: f64, waits: &[&str], start: Option<f64>, end: Option<f64>) -> PlanStep {
    PlanStep {
        step_key: key.to_string(),
        step_label: key.to_string(),
        planned_span: span,
        waits_for: waits.iter().map(|s| s.to_string()).collect(),
        actual_start: start,
        actual_end: end,
        step_mark: None,
    }
}

#[test]
fn waiting_step_has_no_bar_and_running_grows_with_clock() {
    let steps = vec![
        pstep("a", 10.0, &[], Some(0.0), Some(4.0)),
        pstep("b", 10.0, &["a"], None, None),
    ];
    let rows = project(&steps, 6.0);
    assert_eq!(rows[0].state, StepState::Done);
    assert_eq!(rows[1].state, StepState::Running);
    assert!(close(rows[1].bar_end - rows[1].start, 2.0));
    let waiting = project(&steps, 2.0);
    assert_eq!(waiting[1].state, StepState::Waiting);
}

#[test]
fn variance_words_follow_the_time_unit() {
    assert_eq!(variance_words(2.0, "second"), "two seconds behind plan");
    assert_eq!(variance_words(-1.0, "second"), "one second ahead of plan");
    assert_eq!(variance_words(2.0, "minute"), "two minutes behind plan");
    assert_eq!(variance_words(0.0, "minute"), "on time");
}

#[test]
fn signed_figures_use_the_axis_format() {
    let minutes = |v: f64| format!("{v:.0} min");
    assert_eq!(signed_time(2.0, &minutes), "+2 min");
    assert_eq!(signed_time(-1.0, &minutes), "−1 min");
    assert_eq!(signed_time(0.0, &minutes), "0 min");
}

#[test]
fn tick_steps_are_round_and_give_at_most_five_intervals() {
    assert_eq!(tick_step(26.0), 10.0);
    assert_eq!(tick_step(8.0), 2.0);
    assert!(tick_step(0.0).is_finite());
}

fn demo_step(
    key: &str,
    label: &str,
    span: f64,
    waits: &[&str],
    start: Option<f64>,
    end: Option<f64>,
) -> PlanStep {
    PlanStep {
        step_label: label.to_string(),
        ..pstep(key, span, waits, start, end)
    }
}

/// The gallery's six-step run, in minutes, at minute 13.
fn schedule_demo() -> Vec<PlanStep> {
    vec![
        demo_step("gather", "Gather sources", 4.0, &[], Some(0.0), Some(3.0)),
        demo_step(
            "draft",
            "Draft outline",
            4.0,
            &["gather"],
            Some(3.0),
            Some(10.0),
        ),
        demo_step(
            "write_a",
            "Write section A",
            6.0,
            &["draft"],
            Some(10.0),
            None,
        ),
        demo_step("write_b", "Write section B", 6.0, &["write_a"], None, None),
        demo_step("review", "Review", 2.0, &["write_b"], None, None),
        demo_step("publish", "Publish", 2.0, &["review"], None, None),
    ]
}

fn minutes(v: f64) -> String {
    format!("{v:.0} min")
}

fn schedule_app() -> Element {
    rsx! {
        ScheduleVarianceTimeline {
            step_list: schedule_demo(),
            clock_point: 13.0,
            run_purpose: Some("Monthly forecast".to_string()),
            format_time: Some(Callback::new(minutes)),
            time_unit: "minute",
        }
    }
}

#[test]
fn schedule_demo_at_rest_has_one_early_one_late_one_running_and_three_waiting() {
    let html = render(schedule_app);
    assert_eq!(html.matches("data-state=\"done\"").count(), 2);
    assert_eq!(html.matches("data-state=\"running\"").count(), 1);
    assert_eq!(html.matches("data-state=\"waiting\"").count(), 3);
    assert!(html.contains("aria-label=\"Gather sources, Done, one minute ahead of plan\""));
    assert!(html.contains("aria-label=\"Draft outline, Done, three minutes behind plan\""));
    assert!(html.contains("aria-label=\"Write section A, Running, on time\""));
    assert!(
        html.contains("aria-label=\"Write section B, Waiting, projected two minutes behind plan\"")
    );
}

#[test]
fn schedule_summary_gives_elapsed_both_finishes_and_their_difference_in_axis_units() {
    let html = render(schedule_app);
    assert!(html.contains(
        "Elapsed 13 min against planned finish 24 min; estimated finish 26 min (+2 min vs plan)"
    ));
    assert!(html.contains("Plan 24 min"));
    assert!(html.contains("Expected 26 min"));
}

#[test]
fn schedule_draws_no_dependency_links_at_rest() {
    let html = render(schedule_app);
    assert!(!html.contains("kit-variance__edge"));
}

#[test]
fn focusing_review_links_it_to_the_step_it_waits_for_and_to_publish() {
    let steps = schedule_demo();
    assert_eq!(links_for(&steps, "review").len(), 2);
}

#[test]
fn schedule_shows_one_finish_marker_when_plan_and_expected_agree() {
    fn app() -> Element {
        rsx! {
            ScheduleVarianceTimeline {
                step_list: vec![pstep("only", 4.0, &[], Some(0.0), Some(4.0))],
                clock_point: 4.0,
            }
        }
    }
    let html = render(app);
    assert!(html.contains("Finish 0:04"));
    assert!(!html.contains("Expected 0:04"));
}

#[test]
fn plan_starts_dependents_after_their_dependency_and_links_show_both_ways() {
    let steps = vec![
        pstep("a", 5.0, &[], None, None),
        pstep("b", 3.0, &["a"], None, None),
    ];
    let planned = plan(&steps);
    assert!(close(planned[0].0, 0.0));
    assert!(close(planned[1].0, 5.0));
    assert_eq!(links_for(&steps, "a").len(), 1);
    assert_eq!(links_for(&steps, "b").len(), 1);
}

#[test]
fn variance_timeline_renders_rows_with_state() {
    fn app() -> Element {
        rsx! { ScheduleVarianceTimeline { step_list: vec![pstep("fetch", 4.0, &[], Some(0.0), Some(6.0))], clock_point: 6.0 } }
    }
    let html = render(app);
    assert!(html.contains("fetch"));
    assert!(html.contains("done"));
}
