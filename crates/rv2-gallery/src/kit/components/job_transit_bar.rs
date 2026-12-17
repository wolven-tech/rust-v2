use crate::kit::Item;
use dioxus::prelude::*;
use rv2_kit::components::job_transit_bar::{Agent, Endpoint, JobStatus, JobTransitBar};

const START: f64 = 0.4;

const STEP: f64 = 0.02;

const LOOP_END: f64 = 0.98;

const TICK_MS: u32 = 500;

/// Whole-job duration implied by the start: 60% left at 9 min 30 s.
const TOTAL_MS: f64 = 950_000.0;

const TOOK_MS: f64 = 754_000.0;

const STATES: [(&str, JobStatus); 4] = [
    ("Running", JobStatus::Running),
    ("Paused", JobStatus::Paused),
    ("Done", JobStatus::Done),
    ("Failed", JobStatus::Failed),
];

#[component]
pub fn JobTransitBarDemo() -> Element {
    let mut progress = use_signal(|| START);
    let mut status = use_signal(|| JobStatus::Running);
    let mut last = use_signal(String::new);

    use_future(move || async move {
        if !cfg!(target_arch = "wasm32") {
            return;
        }
        loop {
            sleep_ms(TICK_MS).await;
            if status() != JobStatus::Running {
                continue;
            }
            let next = progress() + STEP;
            progress.set(if next > LOOP_END { START } else { next });
        }
    });

    let eta = ((1.0 - progress()) * TOTAL_MS).round();

    rsx! {
        Item { slug: "job-transit-bar", name: "JobTransitBar",
            JobTransitBar {
                from: Endpoint { code: "Warehouse".into(), label: Some("eu-west-2".into()) },
                to: Endpoint { code: "Archive bucket".into(), label: Some("cold tier".into()) },
                progress: progress(),
                status: status(),
                eta_ms: Some(eta),
                took_ms: Some(TOOK_MS),
                agent: Agent { id: "exporter".into(), name: "Exporter".into() },
                title: "Nightly export",
                action_label: Some("Open".to_string()),
                on_action: Some(EventHandler::new(move |_| last.set("open nightly export".into()))),
            }
            div { class: "gl-row", role: "group", "aria-label": "Job state",
                for (label, value) in STATES {
                    button {
                        key: "{label}",
                        r#type: "button",
                        "aria-pressed": if status() == value { "true" } else { "false" },
                        onclick: move |_| status.set(value),
                        "{label}"
                    }
                }
                button {
                    r#type: "button",
                    onclick: move |_| {
                        progress.set(START);
                        status.set(JobStatus::Running);
                    },
                    "Restart"
                }
            }
            div { class: "gl-out", "data-out": "job-transit-bar", "{last()}" }
        }
    }
}

async fn sleep_ms(ms: u32) {
    let _ = document::eval(&format!(
        "await new Promise((resolve) => setTimeout(resolve, {ms})); return true;"
    ))
    .await;
}
