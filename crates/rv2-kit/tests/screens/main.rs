//! SSR and pure-logic tests for the `rv2_kit::screens` modules, one child module per kit module.

#[path = "../common/mod.rs"]
mod common;

mod agent_action_log;
mod agent_memory_manager;
mod agent_roster;
mod agent_run_timeline;
mod agent_schedule_board;
mod agent_skill_library;
mod agent_skill_library_amendment6_agent_skill_library;
mod agent_spend_overview;
mod agent_spend_overview_amendment6_agent_spend_overview;
mod agent_spend_overview_amendment7_agent_spend_overview;
mod agent_task_board;
mod agent_task_list;
mod agent_tool_explorer;
mod agent_tool_explorer_screens_agents;
mod ai_spend_chat_planner;
mod ai_workspace_home;
mod assistant_chat_progress_panel;
mod assistant_chat_sidebars;
mod assistant_naming_step;
mod assistant_persona_step;
mod assistant_ready_step;
mod assistant_ready_step_screens_a;
mod assistant_start_page;
mod automation_canvas;
mod autonomous_run_workspace;
mod autonomous_run_workspace_screens_agents_b;
mod autonomy_settings;
mod chat_built_workflow_studio;
mod company_register;
mod connected_apps_catalogue;
mod decision_queue;
mod delegated_run_chat;
mod file_library;
mod folder_detail;
mod issue_board_screen;
mod knowledge_source_step;
mod model_usage_analytics;
mod multi_agent_run_canvas;
mod multi_agent_run_canvas_screens_agents;
mod multi_agent_run_canvas_screens_agents_b;
mod orchestrator_thread;
mod prompt_test_board;
mod prompt_volume_explorer;
mod regional_visibility_map;
mod revenue_chat_analyst;
mod revenue_overview;
mod run_handoff_review;
mod settings_billing;
mod settings_members_teams;
mod settings_model_access;
mod settings_notification_rules;
mod settings_personal_preferences;
mod settings_privacy_controls;
mod settings_profile;
mod settings_workspace_general;
mod settings_workspace_security;
mod step_item_review;
mod team_run_waterfall;
mod workspace_chat;
mod workspace_frame_flat;
mod workspace_frame_inset;
mod workspace_setup_checklist;

use rv2_kit::screens::revenue_overview::Account;
use rv2_kit::screens::settings_members_teams::{Member, MemberRole};

fn domains(list: &[&str]) -> Vec<String> {
    list.iter().map(|d| d.to_string()).collect()
}

const NOW: u64 = 1_795_219_200_000;

fn account() -> Account {
    Account {
        name: "Ada Lovelace".into(),
        avatar_url: None,
    }
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn member(id: &str, name: &str, role: MemberRole, usage: f64, invited: bool) -> Member {
    Member {
        id: id.into(),
        display_name: Some(name.into()),
        email_address: format!("{}@example.com", name.to_lowercase()),
        member_role: role,
        plan_name: "Team".into(),
        usage_ratio: usage,
        is_invited: invited,
    }
}

fn members() -> Vec<Member> {
    vec![
        member("m1", "Ada", MemberRole::Admin, 0.42, false),
        member("m2", "Grace", MemberRole::Member, 0.8, false),
        member("m3", "Linus", MemberRole::Member, 0.15, false),
        member("m4", "Mira", MemberRole::Viewer, 0.0, true),
    ]
}
