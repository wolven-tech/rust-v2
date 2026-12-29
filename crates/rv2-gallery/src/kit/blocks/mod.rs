pub mod agent_fleet_overview;
pub mod agent_team_session;
pub mod agent_timeline_overview;
pub mod chart_answer_chat;
pub mod client_workspace;
pub mod expandable_panel_strip;
pub mod integration_catalog;
pub mod invoice_credit_pair;
pub mod kanban_task_board;
pub mod metric_overview_board;
pub mod plan_comparison_section;
pub mod run_tree_inspector;
pub mod sales_metrics_panel;
pub mod single_agent_dashboard;

const MIN: u64 = 60_000;

/// Inbox actions from `(id, label)` pairs, in order.
fn inbox_actions(
    pairs: &[(&str, &str)],
) -> Vec<rv2_kit::blocks::agent_fleet_overview::InboxAction> {
    pairs
        .iter()
        .map(
            |(id, label)| rv2_kit::blocks::agent_fleet_overview::InboxAction {
                id: id.to_string(),
                label: label.to_string(),
            },
        )
        .collect()
}
