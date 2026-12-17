use crate::kit::Item;
use crate::kit::screens::{Mode, ModePick, frame};
use dioxus::prelude::*;
use rv2_kit::screens::ai_workspace_home::{
    ActivityDay, AiWorkspaceHome, FileEntry, MonthStat, MonthStats, RecentChat, UsageMeter,
};

#[component]
pub fn HomeDemo() -> Element {
    let mode = use_signal(|| Mode::Data);
    let mut last = use_signal(|| "none".to_string());
    let days: Vec<ActivityDay> = (0..63)
        .map(|i| {
            let (month, day) = match i {
                0..=29 => (9, i + 1),
                30..=60 => (10, i - 29),
                _ => (11, i - 60),
            };
            ActivityDay {
                date: format!("2026-{month:02}-{day:02}"),
                chat_count: ((i * 7) % 9) as u32,
            }
        })
        .collect();
    let recent = vec![
        RecentChat {
            id: "c1".into(),
            entry_title: "Pricing for the spring launch".into(),
            updated_at: "09:12".into(),
        },
        RecentChat {
            id: "c2".into(),
            entry_title: "Draft reply to the hosting vendor".into(),
            updated_at: "Yesterday".into(),
        },
        RecentChat {
            id: "c3".into(),
            entry_title: "Weekly churn summary".into(),
            updated_at: "Mon".into(),
        },
        RecentChat {
            id: "c4".into(),
            entry_title: "Onboarding copy review".into(),
            updated_at: "Sun".into(),
        },
    ];
    let files = vec![
        FileEntry {
            entry_name: "quarterly-board-deck-final-version-seven.pptx".into(),
            extension: "pptx".into(),
            created_at: "09:40".into(),
        },
        FileEntry {
            entry_name: "churn-by-cohort.xlsx".into(),
            extension: "xlsx".into(),
            created_at: "Tue".into(),
        },
        FileEntry {
            entry_name: "launch-notes.md".into(),
            extension: "md".into(),
            created_at: "Mon".into(),
        },
        FileEntry {
            entry_name: "invoice-review.pdf".into(),
            extension: "pdf".into(),
            created_at: "Fri".into(),
        },
    ];
    let stats = MonthStats {
        chats: MonthStat {
            entry_value: 42,
            change_vs_last: 12,
        },
        files_made: MonthStat {
            entry_value: 9,
            change_vs_last: -3,
        },
    };
    rsx! {
        Item { slug: "ai-workspace-home", name: "AiWorkspaceHome",
            ModePick { slug: "ai-workspace-home", mode, last: last() }
            {frame(720, rsx! {
                AiWorkspaceHome {
                    workspace_name: "Harbor lane",
                    account_name: "Harbor Co",
                    activity_days: days,
                    recent_chat_list: recent,
                    hidden_chat_count: 6,
                    usage_meter: UsageMeter { used_units: 2140, unit_limit: 2000, resets_on: "1 Dec".into() },
                    file_list: files,
                    hidden_file_count: 2,
                    month_stats: stats,
                    is_loading: mode() == Mode::Loading,
                    is_empty: mode() == Mode::Empty,
                    on_send: move |text: String| last.set(format!("send: {text}")),
                    on_navigate: move |label: String| last.set(format!("navigate: {label}")),
                    on_open_chat: move |id: String| last.set(format!("open chat: {id}")),
                    on_open_file: move |name: String| last.set(format!("open file: {name}")),
                }
            })}
        }
    }
}
