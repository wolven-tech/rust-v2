use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::ai_workspace_home::{
    ActivityDay, FILE_NAME_CHARS, activity_level, activity_total, change_words, middle_truncate,
    move_index, usage_ratio, usage_words,
};

#[test]
fn activity_grid_totals_and_keyboard_moves() {
    let days: Vec<ActivityDay> = (0..21)
        .map(|i| ActivityDay {
            date: format!("2026-11-{:02}", i + 1),
            chat_count: (i % 4) as u32,
        })
        .collect();
    assert_eq!(
        activity_total(&days),
        (0..21).map(|i| (i % 4) as u32).sum::<u32>()
    );
    assert_eq!(activity_level(0, 4), 0);
    assert_eq!(activity_level(4, 4), 4);
    assert_eq!(move_index(0, 21, &Key::ArrowDown), 1);
    assert_eq!(move_index(0, 21, &Key::ArrowRight), 7);
    assert_eq!(move_index(20, 21, &Key::ArrowRight), 20);
    assert_eq!(move_index(9, 21, &Key::ArrowLeft), 2);
    assert_eq!(move_index(9, 21, &Key::End), 20);
    assert_eq!(move_index(9, 21, &Key::Home), 0);
}

#[test]
fn usage_and_changes_are_stated_in_words() {
    assert_eq!(
        usage_words(2400, 2000),
        "Limit reached: 2,400 of 2,000 units used."
    );
    assert_eq!(usage_words(1200, 2000), "1,200 of 2,000 units used.");
    assert_eq!(usage_ratio(3000, 2000), 1.0);
    assert_eq!(change_words(12, "last month"), "up 12 on last month");
    assert_eq!(change_words(-3, "last month"), "down 3 on last month");
    assert_eq!(change_words(0, "last month"), "same as last month");
}

#[test]
fn long_file_names_keep_their_extension() {
    let name = "quarterly-board-deck-final-version-seven.pptx";
    let short = middle_truncate(name, 24);
    assert!(short.chars().count() <= 24, "{short}");
    assert!(short.ends_with(".pptx"), "{short}");
    assert!(short.contains('…'));
    assert_eq!(middle_truncate("short.md", 24), "short.md");
    let fitted = middle_truncate(name, FILE_NAME_CHARS);
    assert!(fitted.chars().count() <= FILE_NAME_CHARS, "{fitted}");
    assert!(fitted.ends_with(".pptx"), "{fitted}");
}

fn home_empty_app() -> Element {
    rsx! {
        rv2_kit::screens::ai_workspace_home::AiWorkspaceHome {
            usage_meter: rv2_kit::screens::ai_workspace_home::UsageMeter { used_units: 0, unit_limit: 100, resets_on: "1 Dec".into() },
            month_stats: rv2_kit::screens::ai_workspace_home::MonthStats {
                chats: rv2_kit::screens::ai_workspace_home::MonthStat { entry_value: 0, change_vs_last: 0 },
                files_made: rv2_kit::screens::ai_workspace_home::MonthStat { entry_value: 0, change_vs_last: 0 },
            },
            is_empty: true,
            on_send: move |_: String| {},
        }
    }
}

#[test]
fn workspace_home_empty_state_names_the_composer_button() {
    let html = render(home_empty_app);
    assert!(html.contains("Nothing here yet"), "{html}");
    assert!(html.contains("Start a chat"), "{html}");
}

fn home_eyebrow_app() -> Element {
    use rv2_kit::screens::ai_workspace_home::{AiWorkspaceHome, MonthStat, MonthStats, UsageMeter};
    rsx! {
        AiWorkspaceHome {
            workspace_name: "Harbor lane",
            account_name: "Harbor Co",
            usage_meter: UsageMeter { used_units: 0, unit_limit: 10, resets_on: "1 Dec".to_string() },
            month_stats: MonthStats {
                chats: MonthStat { entry_value: 0, change_vs_last: 0 },
                files_made: MonthStat { entry_value: 0, change_vs_last: 0 },
            },
            on_send: move |_: String| {},
        }
    }
}

#[test]
fn home_eyebrow_names_the_workspace_and_the_account() {
    let html = render(home_eyebrow_app);
    assert!(html.contains("Harbor lane · Harbor Co"), "{html}");
}

fn home_loading_while_empty_app() -> Element {
    use rv2_kit::screens::ai_workspace_home::{AiWorkspaceHome, MonthStat, MonthStats, UsageMeter};
    rsx! {
        AiWorkspaceHome {
            usage_meter: UsageMeter { used_units: 0, unit_limit: 10, resets_on: "1 Dec".to_string() },
            month_stats: MonthStats {
                chats: MonthStat { entry_value: 0, change_vs_last: 0 },
                files_made: MonthStat { entry_value: 0, change_vs_last: 0 },
            },
            is_empty: true,
            is_loading: true,
            on_send: move |_: String| {},
        }
    }
}

#[test]
fn loading_shows_the_skeleton_even_before_the_host_knows_the_home_is_empty() {
    let html = render(home_loading_while_empty_app);
    assert!(html.contains("aria-busy=\"true\""), "{html}");
    assert!(!html.contains("Nothing here yet"), "{html}");
}
