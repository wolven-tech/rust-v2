use crate::kit::{Item, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn RunCheckpointRailDemo() -> Element {
    use rv2_kit::agents::run_checkpoint_rail::{
        CheckpointEntry, RunCheckpointRail, RunState, append_restart,
    };
    let mut last = use_signal(String::new);
    let entry = |id: &str,
                 label: &str,
                 state: RunState,
                 follows: Option<&str>,
                 started: u64,
                 files: u32,
                 spend: f64| {
        CheckpointEntry {
            id: id.into(),
            label: label.into(),
            glyph: None,
            follows_id: follows.map(|f| f.to_string()),
            run_state: state,
            started_ms: Some(started),
            file_count: Some(files),
            spend: Some(spend),
        }
    };
    let ago = |minutes: u64| gallery_now() - minutes * 60_000;
    let mut entries = use_signal(|| {
        vec![
            CheckpointEntry {
                glyph: Some("P".into()),
                ..entry(
                    "c1",
                    "Plan approved",
                    RunState::Done,
                    None,
                    ago(41),
                    3,
                    0.04,
                )
            },
            entry(
                "c2",
                "Drafted section 1",
                RunState::Done,
                Some("c1"),
                ago(32),
                5,
                0.09,
            ),
            entry(
                "c3",
                "Review pass",
                RunState::Running,
                Some("c2"),
                ago(4),
                1,
                0.02,
            ),
        ]
    });
    let mut current = use_signal(|| Some("c3".to_string()));
    let mut branched = use_signal(|| {
        vec![
            CheckpointEntry {
                glyph: Some("P".into()),
                ..entry(
                    "c1",
                    "Plan approved",
                    RunState::Done,
                    None,
                    ago(41),
                    3,
                    0.04,
                )
            },
            entry(
                "c2",
                "Drafted section 1",
                RunState::Done,
                Some("c1"),
                ago(32),
                5,
                0.09,
            ),
            CheckpointEntry {
                glyph: Some("T".into()),
                ..entry(
                    "c3",
                    "Figures and tables",
                    RunState::Failed,
                    Some("c2"),
                    ago(17),
                    2,
                    0.05,
                )
            },
            entry(
                "c4",
                "Rewrite section 2",
                RunState::Running,
                Some("c2"),
                ago(12),
                3,
                0.08,
            ),
        ]
    });
    let mut branched_current = use_signal(|| Some("c4".to_string()));
    let mut restarts = use_signal(|| 0usize);
    rsx! {
        Item { slug: "run-checkpoint-rail", name: "RunCheckpointRail",
            RunCheckpointRail {
                entries: entries(),
                current_id: current(),
                goal_text: "Write the report",
                clock_ms: Some(gallery_now()),
                on_restart_from: move |e: CheckpointEntry| {
                    last.set(format!("restart {}", e.id));
                    restarts += 1;
                    let next_id = format!("r{}", restarts());
                    let started = gallery_now();
                    entries.with_mut(|list| {
                        *list = append_restart(list, &e.id, &next_id, &format!("Restarted from {}", e.label));
                        if let Some(added) = list.last_mut() {
                            added.started_ms = Some(started);
                        }
                    });
                    current.set(Some(next_id));
                },
            }
            div { class: "gl-out", "data-out": "run-checkpoint-rail", "{last()}" }
        }
        Item { slug: "run-checkpoint-rail-branched", name: "RunCheckpointRail",
            RunCheckpointRail {
                entries: branched(),
                current_id: branched_current(),
                goal_text: "Write the report",
                clock_ms: Some(gallery_now()),
                on_restart_from: move |e: CheckpointEntry| {
                    last.set(format!("restart {}", e.id));
                    restarts += 1;
                    let next_id = format!("r{}", restarts());
                    let started = gallery_now();
                    branched.with_mut(|list| {
                        *list = append_restart(list, &e.id, &next_id, &format!("Restarted from {}", e.label));
                        if let Some(added) = list.last_mut() {
                            added.started_ms = Some(started);
                        }
                    });
                    branched_current.set(Some(next_id));
                },
            }
            div { class: "gl-out", "data-out": "run-checkpoint-rail-branched", "{last()}" }
        }
    }
}
