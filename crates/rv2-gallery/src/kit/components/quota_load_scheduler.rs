use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn QuotaLoadSchedulerDemo() -> Element {
    use rv2_kit::components::quota_load_scheduler::{
        CurveEmphasis, DayKind, Deadline, PlannedRun, QuotaLoadScheduler, RunDays,
    };
    let mut last = use_signal(String::new);
    let run = |id: &str, name: &str, start: f64, peak: f64| PlannedRun {
        run_id: id.into(),
        run_name: name.into(),
        start_minute: start,
        peak_tokens_per_min: peak,
        rise_minutes: 10.0,
        tail_half_life_minutes: 30.0,
        run_days: RunDays::Weekdays,
        curve_emphasis: CurveEmphasis::Normal,
    };
    let mut runs = use_signal(|| {
        vec![
            run("ledger", "Ledger sync", 540.0, 40_000.0),
            run("index", "Index rebuild", 780.0, 90_000.0),
            run("report", "Report writer", 930.0, 50_000.0),
            run("invoice", "Invoice render", 1_140.0, 30_000.0),
        ]
    });
    let measured: Vec<f64> = (0..271)
        .map(|i| 1_500.0 + 1_200.0 * ((i as f64) / 25.0).sin().abs())
        .collect();
    let mut ceiling = use_signal(|| 100_000.0_f64);
    let deadline = Deadline {
        at_minute: 1_380.0,
        marker_label: "Nightly close".into(),
    };
    rsx! {
        Item { slug: "quota-load-scheduler", name: "QuotaLoadScheduler",
            div { class: "gl-row", role: "group", "aria-label": "Ceiling",
                for (value, label) in [(100_000.0, "Ceiling 100k"), (60_000.0, "Ceiling 60k")] {
                    button {
                        r#type: "button",
                        "aria-pressed": if ceiling() == value { "true" } else { "false" },
                        onclick: move |_| ceiling.set(value),
                        "{label}"
                    }
                }
            }
            QuotaLoadScheduler {
                run_list: Some(runs()),
                provider_ceiling_per_min: ceiling(),
                safety_ratio: 0.8,
                window_start_hour: 6.0,
                deadline_marker: Some(deadline),
                now_minute: Some(630.0),
                measured_load: Some(measured),
                day_kind: DayKind::Weekdays,
                on_focus_change: move |id: String| last.set(format!("focus {id}")),
                on_runs_change: move |r: Vec<PlannedRun>| {
                    last.set(format!("runs {}", r.len()));
                    runs.set(r);
                },
                board_title: "Rate limit",
            }
            div { class: "gl-out", "data-out": "quota-load-scheduler", "{last()}" }
        }
    }
}
