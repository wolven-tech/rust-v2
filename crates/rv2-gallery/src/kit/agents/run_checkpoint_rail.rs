use crate::kit::{Item, NOW_MS};
use dioxus::prelude::*;
use rv2_kit::agents::run_checkpoint_rail::{
    CheckpointEntry, RunCheckpointRail, RunState, append_restart,
};

fn entry(
    id: &str,
    label: &str,
    state: RunState,
    follows: Option<&str>,
    minutes_ago: u64,
    files: u32,
    spend: f64,
) -> CheckpointEntry {
    CheckpointEntry {
        id: id.into(),
        label: label.into(),
        glyph: None,
        follows_id: follows.map(str::to_string),
        run_state: state,
        started_ms: Some(NOW_MS - minutes_ago * 60_000),
        file_count: Some(files),
        spend: Some(spend),
    }
}

/// The plan and first draft both rails start from.
fn opening() -> Vec<CheckpointEntry> {
    vec![
        CheckpointEntry {
            glyph: Some("P".into()),
            ..entry("c1", "Plan approved", RunState::Done, None, 41, 3, 0.04)
        },
        entry(
            "c2",
            "Drafted section 1",
            RunState::Done,
            Some("c1"),
            32,
            5,
            0.09,
        ),
    ]
}

/// Appends a restart from `from` to `list` and returns the new checkpoint's id.
fn restart(list: &mut Vec<CheckpointEntry>, from: &CheckpointEntry, next_id: String) -> String {
    *list = append_restart(
        list,
        &from.id,
        &next_id,
        &format!("Restarted from {}", from.label),
    );
    if let Some(added) = list.last_mut() {
        added.started_ms = Some(NOW_MS);
    }
    next_id
}

#[component]
pub fn RunCheckpointRailDemo() -> Element {
    let mut last = use_signal(String::new);
    let mut entries = use_signal(|| {
        let mut list = opening();
        list.push(entry(
            "c3",
            "Review pass",
            RunState::Running,
            Some("c2"),
            4,
            1,
            0.02,
        ));
        list
    });
    let mut current = use_signal(|| Some("c3".to_string()));
    let mut branched = use_signal(|| {
        let mut list = opening();
        list.push(CheckpointEntry {
            glyph: Some("T".into()),
            ..entry(
                "c3",
                "Figures and tables",
                RunState::Failed,
                Some("c2"),
                17,
                2,
                0.05,
            )
        });
        list.push(entry(
            "c4",
            "Rewrite section 2",
            RunState::Running,
            Some("c2"),
            12,
            3,
            0.08,
        ));
        list
    });
    let mut branched_current = use_signal(|| Some("c4".to_string()));
    let mut restarts = use_signal(|| 0usize);
    let mut next_restart_id = move |e: &CheckpointEntry| {
        last.set(format!("restart {}", e.id));
        restarts += 1;
        format!("r{}", restarts())
    };
    rsx! {
        Item { slug: "run-checkpoint-rail", name: "RunCheckpointRail",
            RunCheckpointRail {
                entries: entries(),
                current_id: current(),
                goal_text: "Write the report",
                clock_ms: Some(NOW_MS),
                on_restart_from: move |e: CheckpointEntry| {
                    let next_id = next_restart_id(&e);
                    current.set(Some(entries.with_mut(|list| restart(list, &e, next_id))));
                },
            }
            div { class: "gl-out", "data-out": "run-checkpoint-rail", "{last()}" }
        }
        Item { slug: "run-checkpoint-rail-branched", name: "RunCheckpointRail",
            RunCheckpointRail {
                entries: branched(),
                current_id: branched_current(),
                goal_text: "Write the report",
                clock_ms: Some(NOW_MS),
                on_restart_from: move |e: CheckpointEntry| {
                    let next_id = next_restart_id(&e);
                    branched_current.set(Some(branched.with_mut(|list| restart(list, &e, next_id))));
                },
            }
            div { class: "gl-out", "data-out": "run-checkpoint-rail-branched", "{last()}" }
        }
    }
}
