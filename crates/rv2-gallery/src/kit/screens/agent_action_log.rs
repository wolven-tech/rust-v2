use crate::kit::screens::DAY;
use crate::kit::{Item, gallery_now};
use dioxus::prelude::*;
use rv2_kit::screens::agent_action_log::{
    Actor, AgentActionLog, AppRecord, DetailRow, StepRecord as LogStep, UndoWindow,
};

#[component]
pub fn AgentActionLogDemo() -> Element {
    // Rest state: 16:42 today, so the Today rows (16:30 and earlier) are in the past.
    let now = gallery_now() + (16 * 60 + 42) * 60_000;
    let today = now - now % DAY;
    let at = |day_offset: u64, hour: u64, minute: u64| {
        today - day_offset * DAY + (hour * 60 + minute) * 60_000
    };
    let step = |id: &str,
                occurred_at: u64,
                app_id: &str,
                sentence: &str,
                task: &str,
                actor: Actor,
                approved_at: Option<u64>|
     -> LogStep {
        LogStep {
            id: id.into(),
            occurred_at,
            app_id: app_id.into(),
            sentence: sentence.into(),
            task_name: Some(task.into()),
            actor,
            rule_label: None,
            approved_at,
            detail_rows: vec![],
            preview_lines: vec![],
            undo_window: None,
            final_reason: None,
            is_undone: false,
            undone_at: None,
            cost_label: None,
        }
    };
    let mut steps = use_signal(|| {
        let mut mail = step(
            "s1",
            at(0, 16, 30),
            "mail",
            "Sent the status email to Dana Ortiz",
            "Weekly update",
            Actor::Approved,
            Some(now - 14 * 60_000),
        );
        mail.rule_label = Some("Client email".into());
        mail.detail_rows = vec![
            DetailRow {
                entry_label: "To".into(),
                entry_value: "Dana Ortiz <dana@acme.example>".into(),
            },
            DetailRow {
                entry_label: "Subject".into(),
                entry_value: "Week 46 status".into(),
            },
        ];
        mail.preview_lines = (1..=7).map(|n| format!("Line {n}: on schedule.")).collect();
        mail.undo_window = Some(UndoWindow {
            available_until: now + 18 * 60_000,
            entry_description: "Recall the email if it is still unread".into(),
        });
        mail.cost_label = Some("0.04 EUR".into());
        let mut refund = step(
            "s2",
            at(0, 16, 4),
            "billing",
            "Issued a refund of 38 to Mara Lind",
            "Billing",
            Actor::Automatic,
            None,
        );
        refund.final_reason = Some("Refunds cannot be reversed once issued.".into());
        let mut staging = step(
            "s3",
            at(0, 15, 38),
            "chat",
            "Posted the staging link in the team channel",
            "Release notes",
            Actor::Automatic,
            None,
        );
        staging.undo_window = Some(UndoWindow {
            available_until: now + 40 * 60_000,
            entry_description: "Delete the message from the channel".into(),
        });
        let mut pull = step(
            "s4",
            at(0, 15, 7),
            "code",
            "Opened pull request 482 to retry failed webhooks",
            "Webhook retries",
            Actor::Automatic,
            None,
        );
        pull.undo_window = Some(UndoWindow {
            available_until: now + 45 * 60_000,
            entry_description: "Close the pull request".into(),
        });
        let mut call = step(
            "s5",
            at(0, 13, 42),
            "calendar",
            "Booked a 30-minute call with Ben Ortega",
            "Onboarding",
            Actor::Approved,
            Some(at(0, 13, 40)),
        );
        call.undo_window = Some(UndoWindow {
            available_until: now + 90 * 60_000,
            entry_description: "Cancel the invitation".into(),
        });
        let mut folder = step(
            "s6",
            at(0, 12, 42),
            "docs",
            "Created the folder for Acme Q4 in Clients",
            "Ingest pipeline",
            Actor::Automatic,
            None,
        );
        folder.undo_window = Some(UndoWindow {
            available_until: now + 120 * 60_000,
            entry_description: "Move the folder to the trash".into(),
        });
        let mut merge = step(
            "s7",
            at(1, 14, 42),
            "code",
            "Merged pull request 479 into main",
            "API migration",
            Actor::Approved,
            Some(at(1, 14, 40)),
        );
        merge.final_reason = Some("Merged commits are kept in the history.".into());
        let mut reminder = step(
            "s8",
            at(1, 11, 42),
            "mail",
            "Sent a payment reminder to Lumen Studio",
            "Billing",
            Actor::Approved,
            Some(at(1, 11, 40)),
        );
        reminder.is_undone = true;
        reminder.undone_at = Some(at(1, 11, 50));
        let mut keys = step(
            "s9",
            at(1, 9, 42),
            "chat",
            "Asked Ben Ortega for the staging keys",
            "Billing",
            Actor::Approved,
            Some(at(1, 9, 40)),
        );
        keys.final_reason = Some("Sent messages cannot be recalled.".into());
        vec![
            mail, refund, staging, pull, call, folder, merge, reminder, keys,
        ]
    });
    let apps = vec![
        AppRecord {
            id: "mail".into(),
            entry_name: "Mail".into(),
            account: Some("dana@acme.example".into()),
            mark: None,
        },
        AppRecord {
            id: "billing".into(),
            entry_name: "Billing".into(),
            account: Some("acme finance".into()),
            mark: None,
        },
        AppRecord {
            id: "chat".into(),
            entry_name: "Chat".into(),
            account: None,
            mark: None,
        },
        AppRecord {
            id: "code".into(),
            entry_name: "Code".into(),
            account: None,
            mark: None,
        },
        AppRecord {
            id: "calendar".into(),
            entry_name: "Calendar".into(),
            account: None,
            mark: None,
        },
        AppRecord {
            id: "docs".into(),
            entry_name: "Docs".into(),
            account: None,
            mark: None,
        },
    ];
    let mut last = use_signal(|| "no callback yet".to_string());
    let empty_apps = apps.clone();
    rsx! {
        Item { slug: "agent-action-log", name: "AgentActionLog",
            div { style: "height: 800px; overflow: auto;",
                AgentActionLog {
                    app_list: apps,
                    step_list: steps(),
                    selected_step_id: Some("s1".to_string()),
                    clock_ms: Some(now),
                    on_undo: move |step: LogStep| {
                        last.set(format!("undo {}", step.id));
                        steps.with_mut(|list| {
                            if let Some(s) = list.iter_mut().find(|s| s.id == step.id) {
                                s.is_undone = true;
                            }
                        });
                    },
                    on_select: move |id: String| last.set(format!("select {id}")),
                    on_open_task: move |name: String| last.set(format!("open task {name}")),
                    on_navigate: move |target: String| last.set(format!("navigate {target}")),
                }
            }
            div { class: "gl-out", "data-out": "agent-action-log", "{last()}" }
        }
        Item { slug: "agent-action-log-empty", name: "AgentActionLog (empty)",
            div { style: "height: 640px; overflow: auto;",
                AgentActionLog {
                    app_list: empty_apps,
                    is_empty: true,
                    clock_ms: Some(now),
                    on_navigate: move |target: String| last.set(format!("navigate {target}")),
                }
            }
        }
        Item { slug: "agent-action-log-loading", name: "AgentActionLog (loading)",
            div { style: "height: 640px; overflow: auto;",
                AgentActionLog { is_loading: true, clock_ms: Some(now) }
            }
        }
    }
}
