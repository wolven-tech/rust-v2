use crate::kit::{Item, NOW_MS};
use dioxus::prelude::*;
use rv2_kit::screens::agent_schedule_board::{
    AgentScheduleBoard, HistoryEntry, MarkState, Outcome, RunTime, ScheduleRecord,
};

/// `past` and `upcoming` are minutes from now; each past run carries its own state.
fn sched(
    id: &str,
    name: &str,
    cadence: &str,
    past: &[(i64, MarkState)],
    upcoming: &[i64],
    paused: bool,
    last: Outcome,
) -> ScheduleRecord {
    let at = |minutes: i64| (NOW_MS as i64 + minutes * 60_000) as u64;
    let mut run_times: Vec<RunTime> = past
        .iter()
        .map(|(minutes, state)| RunTime {
            at_ms: at(*minutes),
            run_state: *state,
            progress_percent: None,
        })
        .collect();
    run_times.extend(upcoming.iter().map(|minutes| RunTime {
        at_ms: at(*minutes),
        run_state: MarkState::Upcoming,
        progress_percent: None,
    }));
    ScheduleRecord {
        id: id.into(),
        entry_name: name.into(),
        project_name: Some("Support".into()),
        brief_summary: Some("Summarise the ticket queue".into()),
        cadence_text: cadence.into(),
        run_times,
        duration_seconds: Some(900),
        is_paused: paused,
        history_log: vec![HistoryEntry {
            at_ms: at(-60),
            outcome: last,
            summary: "Summary sent".into(),
            cost_label: Some("$0.31".into()),
        }],
        cost_per_run_label: Some("$0.31".into()),
    }
}

#[component]
pub fn AgentScheduleBoardDemo() -> Element {
    // A live clock would re-key every Skip button each tick: run times are
    // absolute, so they must not be rebuilt from the moving gallery clock.
    let now = NOW_MS;
    let schedules = vec![
        sched(
            "sum",
            "Ticket summary",
            "Every 2 hours",
            &[(-240, MarkState::Done)],
            &[45, 105, 165, 225, 285],
            false,
            Outcome::Done,
        ),
        sched(
            "tri",
            "Triage",
            "Every 3 hours",
            &[(-180, MarkState::Done)],
            &[150],
            false,
            Outcome::Done,
        ),
        sched(
            "digest",
            "Daily digest",
            "Daily at 09:00",
            &[(-120, MarkState::Failed)],
            &[420],
            false,
            Outcome::Failed,
        ),
        sched(
            "churn",
            "Churn watch",
            "Every 6 hours",
            &[(-60, MarkState::Done)],
            &[360],
            false,
            Outcome::Done,
        ),
        sched(
            "billing",
            "Billing check",
            "Every hour",
            &[],
            &[480, 600],
            false,
            Outcome::Done,
        ),
        sched(
            "qa",
            "QA sweep",
            "Weekdays at 08:30",
            &[],
            &[540],
            false,
            Outcome::Done,
        ),
        sched(
            "review",
            "Weekly review",
            "Mondays at 10:00",
            &[],
            &[60, 180],
            true,
            Outcome::Done,
        ),
    ];
    let mut last = use_signal(|| "no callback yet".to_string());
    rsx! {
        Item { slug: "agent-schedule-board", name: "AgentScheduleBoard",
            div { style: "height: 640px; overflow: auto;",
                AgentScheduleBoard {
                    schedule_list: schedules,
                    now_ms: now,
                    selected_schedule_id: Some("sum".to_string()),
                    on_pause: move |(id, paused): (String, bool)| last.set(format!("pause {id} {paused}")),
                    on_run_now: move |id: String| last.set(format!("run now {id}")),
                    on_skip: move |(id, at, skipped): (String, u64, bool)| last.set(format!("skip {id} {at} {skipped}")),
                    on_select: move |id: String| last.set(format!("select {id}")),
                    on_navigate: move |target: String| last.set(format!("navigate {target}")),
                }
            }
            div { class: "gl-out", "data-out": "agent-schedule-board", "{last()}" }
        }
        Item { slug: "agent-schedule-board-empty", name: "AgentScheduleBoard (empty)",
            div { style: "height: 640px; overflow: auto;",
                AgentScheduleBoard { is_empty: true, now_ms: now }
            }
        }
        Item { slug: "agent-schedule-board-loading", name: "AgentScheduleBoard (loading)",
            div { style: "height: 640px; overflow: auto;",
                AgentScheduleBoard { is_loading: true, now_ms: now }
            }
        }
    }
}
