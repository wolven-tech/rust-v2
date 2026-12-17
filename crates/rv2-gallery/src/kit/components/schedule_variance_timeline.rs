use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn ScheduleVarianceTimelineDemo() -> Element {
    use rv2_kit::components::schedule_variance_timeline::{PlanStep, ScheduleVarianceTimeline};
    let step = |key: &str,
                label: &str,
                span: f64,
                waits: Vec<String>,
                start: Option<f64>,
                end: Option<f64>| PlanStep {
        step_key: key.into(),
        step_label: label.into(),
        planned_span: span,
        waits_for: waits,
        actual_start: start,
        actual_end: end,
        step_mark: None,
    };
    rsx! {
        Item { slug: "schedule-variance-timeline", name: "ScheduleVarianceTimeline",
            ScheduleVarianceTimeline {
                step_list: vec![
                    step("gather", "Gather sources", 4.0, vec![], Some(0.0), Some(3.0)),
                    step("draft", "Draft outline", 4.0, vec!["gather".to_string()], Some(3.0), Some(10.0)),
                    step("write_a", "Write section A", 6.0, vec!["draft".to_string()], Some(10.0), None),
                    step("write_b", "Write section B", 6.0, vec!["write_a".to_string()], None, None),
                    step("review", "Review", 2.0, vec!["write_b".to_string()], None, None),
                    step("publish", "Publish", 2.0, vec!["review".to_string()], None, None),
                ],
                clock_point: 13.0,
                run_purpose: Some("Draft report".to_string()),
                format_time: Some(Callback::new(|m: f64| format!("{m:.0} min"))),
                time_unit: "minute",
                board_title: "Plan vs actual",
            }
        }
    }
}
