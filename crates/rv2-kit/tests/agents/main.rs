//! SSR and pure-logic tests for the `rv2_kit::agents` modules, one child module per kit module.

#[path = "../common/mod.rs"]
mod common;

mod agent_clash_map;
mod agent_folder_browser;
mod background_task_inbox;
mod baton_pass_log;
mod call_log_waterfall;
mod co_editing_presence;
mod delegation_card_tree;
mod editable_step_plan;
mod exchange_diagram;
mod mid_run_note_panel;
mod overnight_run_digest;
mod ownership_escalation_chart;
mod parallel_probe_feed;
mod parallel_span_timeline;
mod request_routing_map;
mod reversible_change_log;
mod run_call_flame_graph;
mod run_checkpoint_rail;
mod run_process_lanes;
mod run_state_diagram;
mod run_timeline_rows;
mod single_agent_stage;
mod single_run_status_card;
mod step_loop_row;
mod step_progress_list;
mod sub_run_tree;
mod time_allocation_strip;
mod tool_call_network;
mod transit_route_map;
mod work_item_rotator;
mod work_queue_flow;
mod worker_fleet_panel;

use rv2_kit::agents::worker_fleet_panel::{FleetState, SubAgent};

fn sub(id: &str, state: FleetState, spend: f64) -> SubAgent {
    SubAgent {
        id: id.to_string(),
        name: id.to_string(),
        assignment: String::new(),
        model_label: None,
        state,
        work_items: Vec::new(),
        spend: Some(spend),
        question: None,
        failure_text: None,
        children: Vec::new(),
    }
}
