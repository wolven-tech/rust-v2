pub mod agent_action_log;
pub mod agent_memory_manager;
pub mod agent_roster;
pub mod agent_run_timeline;
pub mod agent_schedule_board;
pub mod agent_skill_library;
pub mod agent_spend_overview;
pub mod agent_task_board;
pub mod agent_task_list;
pub mod agent_tool_explorer;
pub mod ai_spend_chat_planner;
pub mod ai_workspace_home;
pub mod assistant_chat_progress_panel;
pub mod assistant_chat_sidebars;
pub mod assistant_naming_step;
pub mod assistant_persona_step;
pub mod assistant_ready_step;
pub mod assistant_start_page;
pub mod automation_canvas;
pub mod autonomous_run_workspace;
pub mod autonomy_settings;
pub mod chat_built_workflow_studio;
pub mod company_register;
pub mod connected_apps_catalogue;
pub mod decision_queue;
pub mod delegated_run_chat;
pub mod file_library;
pub mod folder_detail;
pub mod issue_board_screen;
pub mod knowledge_source_step;
pub mod model_usage_analytics;
pub mod multi_agent_run_canvas;
pub mod orchestrator_thread;
pub mod prompt_test_board;
pub mod prompt_volume_explorer;
pub mod regional_visibility_map;
pub mod revenue_chat_analyst;
pub mod revenue_overview;
pub mod run_handoff_review;
pub mod settings_billing;
pub mod settings_members_teams;
pub mod settings_model_access;
pub mod settings_notification_rules;
pub mod settings_personal_preferences;
pub mod settings_privacy_controls;
pub mod settings_profile;
pub mod settings_workspace_general;
pub mod settings_workspace_security;
pub mod step_item_review;
pub mod team_run_waterfall;
pub mod workspace_chat;
pub mod workspace_frame_flat;
pub mod workspace_frame_inset;
pub mod workspace_setup_checklist;

use dioxus::prelude::*;
use rv2_kit::screens::agent_tool_explorer::{CallRecord, CallState};
use rv2_kit::screens::orchestrator_thread::{RowState, ToolRow};
use rv2_kit::screens::settings_billing::{BillInterval, BreakdownLine, CurrentPlan};
use rv2_kit::screens::settings_profile::{ProfileRecord, WeekStart};
use rv2_kit::screens::workspace_frame_inset::{ChatRow, FrameAccount, MenuIcon, MenuItem};

/// A fixed-height frame: screens render as pages, so the demo gives them a page's height.
fn frame(height: u32, children: Element) -> Element {
    rsx! {
        div { class: "gl-canvas", style: "height: {height}px; overflow: auto; padding: 0;", {children} }
    }
}

fn domains(list: &[&str]) -> Vec<String> {
    list.iter().map(|d| d.to_string()).collect()
}

const DAY: u64 = 86_400_000;

fn call(id: &str, tool: &str, state: CallState, at: u64, ms: Option<u64>) -> CallRecord {
    CallRecord {
        id: id.into(),
        tool_id: tool.into(),
        started_at: at,
        duration_ms: ms,
        call_state: state,
        input_data: format!("{tool} request"),
        output_data: Some("ok".into()),
        error_text: (state == CallState::Failed).then(|| "timeout".to_string()),
        token_count: Some(420),
        run_id: Some("run-7f2".to_string()),
    }
}

fn tool(id: &str, label: &str, state: RowState, ms: Option<u64>) -> ToolRow {
    ToolRow {
        id: id.into(),
        entry_label: label.into(),
        row_state: state,
        duration_ms: ms,
        error_text: None,
    }
}

/// Which state the demo host passes: the data, the loading skeleton or the empty state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Data,
    Loading,
    Empty,
}

/// Picks the demo state and shows the last callback the screen fired.
#[component]
pub fn ModePick(slug: &'static str, mode: Signal<Mode>, last: String) -> Element {
    let current = mode();
    let data_on = current == Mode::Data;
    let loading_on = current == Mode::Loading;
    let empty_on = current == Mode::Empty;
    rsx! {
        div { style: "display: flex; gap: 8px; align-items: center; flex-wrap: wrap; margin-bottom: 8px;",
            button { r#type: "button", "aria-pressed": "{data_on}", onclick: move |_| mode.set(Mode::Data), "Data" }
            button { r#type: "button", "aria-pressed": "{loading_on}", onclick: move |_| mode.set(Mode::Loading), "Loading" }
            button { r#type: "button", "aria-pressed": "{empty_on}", onclick: move |_| mode.set(Mode::Empty), "Empty" }
            div { class: "gl-out", "data-out": "{slug}", "{last}" }
        }
    }
}

const FRAME_HEIGHT: &str = "height: 720px; padding: 0; overflow: hidden;";

fn menu() -> Vec<MenuItem> {
    vec![
        MenuItem {
            item_label: "New chat".into(),
            item_icon: MenuIcon::Chat,
        },
        MenuItem {
            item_label: "Folders".into(),
            item_icon: MenuIcon::Folder,
        },
        MenuItem {
            item_label: "Integrations".into(),
            item_icon: MenuIcon::Plug,
        },
    ]
}

fn chats() -> Vec<ChatRow> {
    vec![
        ChatRow {
            id: "c1".into(),
            title: "Pricing review".into(),
            pinned: true,
            unread: false,
            project_id: None,
            section: None,
        },
        ChatRow {
            id: "c2".into(),
            title: "Hiring plan Q1".into(),
            pinned: false,
            unread: true,
            project_id: Some("Growth".into()),
            section: None,
        },
        ChatRow {
            id: "c3".into(),
            title: "Board notes".into(),
            pinned: false,
            unread: false,
            project_id: None,
            section: None,
        },
    ]
}

fn account() -> FrameAccount {
    FrameAccount {
        name: "Decebal Dobrica".into(),
        avatar_url: None,
        email: Some("decebal@example.com".into()),
    }
}

fn profile() -> ProfileRecord {
    ProfileRecord {
        first_name: "Decebal".into(),
        last_name: "Dobrica".into(),
        account_email: "decebal@example.com".into(),
        job_role: Some("Founder".into()),
        time_zone: "Europe/Bucharest".into(),
        week_start: WeekStart::Monday,
        personal_context: "I run a small product team building planning tools.".into(),
        avatar_url: Some("data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' width='56' height='56'><rect width='56' height='56' fill='%23475569'/></svg>".into()),
        has_password: false,
    }
}

fn plan() -> CurrentPlan {
    CurrentPlan {
        name: "Team".into(),
        price_per_seat: "€18".into(),
        interval: BillInterval::Month,
        seats_used: 6,
        seats_total: 10,
        renews_on: "1 Dec 2026".into(),
        upcoming_amount: "€108".into(),
        breakdown: vec![
            BreakdownLine {
                label: "Seats (6 × €18)".into(),
                amount: "€108".into(),
            },
            BreakdownLine {
                label: "Storage add-on".into(),
                amount: "€0".into(),
            },
        ],
    }
}
