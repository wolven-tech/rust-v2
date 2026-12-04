//! The second spec room's items, one demo module each.

use dioxus::prelude::*;

use super::Section;

pub mod agent_folder_browser;
pub mod agent_handover_scene;
pub mod call_log_waterfall;
pub mod case_plan_board;
pub mod chat_built_workflow_studio;
pub mod context_folding_meter;
pub mod daily_tool_usage_field;
pub mod data_flow_risk_map;
pub mod delegated_run_chat;
pub mod folded_colour_backdrop;
pub mod folded_warm_backdrop;
pub mod grounded_field_extraction_map;
pub mod guarded_decision_flow;
pub mod hourly_latency_band;
pub mod job_transit_bar;
pub mod live_voice_call_card;
pub mod model_usage_analytics;
pub mod ownership_escalation_chart;
pub mod per_run_token_ceiling;
pub mod policy_gate_funnel;
pub mod policy_rule_table;
pub mod prompt_volume_explorer;
pub mod regional_visibility_map;
pub mod research_run_board;
pub mod run_call_flame_graph;
pub mod run_handoff_review;
pub mod run_state_diagram;
pub mod run_time_window;
pub mod single_agent_dashboard;
pub mod spend_flow_diagram;
pub mod step_item_review;
pub mod step_loop_row;
pub mod task_relay_playback;
pub mod team_run_waterfall;
pub mod tidal_wash_backdrop;
pub mod time_allocation_strip;
pub mod token_readiness_net;
pub mod transit_route_map;
pub mod wait_chain_timeline;
pub mod work_item_rotator;

#[component]
pub fn Fresh() -> Element {
    rsx! {
        Section { id: "fresh", title: "Second spec room",
            work_item_rotator::WorkItemRotatorDemo {}
            ownership_escalation_chart::OwnershipEscalationChartDemo {}
            step_loop_row::StepLoopRowDemo {}
            run_state_diagram::RunStateDiagramDemo {}
            case_plan_board::CasePlanBoardDemo {}
            time_allocation_strip::TimeAllocationStripDemo {}
            run_call_flame_graph::RunCallFlameGraphDemo {}
            context_folding_meter::ContextFoldingMeterDemo {}
            transit_route_map::TransitRouteMapDemo {}
            agent_folder_browser::AgentFolderBrowserDemo {}
            policy_rule_table::PolicyRuleTableDemo {}
            guarded_decision_flow::GuardedDecisionFlowDemo {}
            task_relay_playback::TaskRelayPlaybackDemo {}
            research_run_board::ResearchRunBoardDemo {}
            wait_chain_timeline::WaitChainTimelineDemo {}
            policy_gate_funnel::PolicyGateFunnelDemo {}
            token_readiness_net::TokenReadinessNetDemo {}
            hourly_latency_band::HourlyLatencyBandDemo {}
            job_transit_bar::JobTransitBarDemo {}
            grounded_field_extraction_map::GroundedFieldExtractionMapDemo {}
            data_flow_risk_map::DataFlowRiskMapDemo {}
            run_time_window::RunTimeWindowDemo {}
            spend_flow_diagram::SpendFlowDiagramDemo {}
            daily_tool_usage_field::DailyToolUsageFieldDemo {}
            per_run_token_ceiling::PerRunTokenCeilingDemo {}
            call_log_waterfall::CallLogWaterfallDemo {}
            live_voice_call_card::LiveVoiceCallCardDemo {}
            delegated_run_chat::DelegatedRunChatDemo {}
            regional_visibility_map::RegionalVisibilityMapDemo {}
            step_item_review::StepItemReviewDemo {}
            team_run_waterfall::TeamRunWaterfallDemo {}
            agent_handover_scene::AgentHandoverSceneDemo {}
            model_usage_analytics::ModelUsageAnalyticsDemo {}
            chat_built_workflow_studio::ChatBuiltWorkflowStudioDemo {}
            prompt_volume_explorer::PromptVolumeExplorerDemo {}
            run_handoff_review::RunHandoffReviewDemo {}
            folded_warm_backdrop::FoldedWarmBackdropDemo {}
            single_agent_dashboard::SingleAgentDashboardDemo {}
            tidal_wash_backdrop::TidalWashBackdropDemo {}
            folded_colour_backdrop::FoldedColourBackdropDemo {}
        }
    }
}
