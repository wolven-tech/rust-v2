//! SSR and pure-logic tests for the `rv2_kit::blocks` modules, one child module per kit module.

#[path = "../common/mod.rs"]
mod common;

mod agent_fleet_overview;
mod agent_fleet_overview_blocks;
mod agent_team_session;
mod agent_timeline_overview;
mod chart_answer_chat;
mod client_workspace;
mod expandable_panel_strip;
mod integration_catalog;
mod invoice_credit_pair;
mod kanban_task_board;
mod metric_overview_board;
mod plan_comparison_section;
mod run_tree_inspector;
mod sales_metrics_panel;
mod single_agent_dashboard;

use dioxus::prelude::*;
use rv2_kit::blocks::client_workspace::{ItemKind, Reference, TimelineItem};
use rv2_kit::blocks::sales_metrics_panel::Ranked;

const NOW: u64 = 10_000_000_000;

const MIN: u64 = 60_000;

fn css_rule<'a>(css: &'a str, selector: &str) -> &'a str {
    css.split(&format!("{selector} {{"))
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .unwrap_or_else(|| panic!("rule {selector} missing"))
}

fn item(id: &str, kind: ItemKind, text: &str, at: u64, refs: Vec<Reference>) -> TimelineItem {
    TimelineItem {
        id: id.into(),
        kind,
        author: "Ana".into(),
        at_ms: at,
        title: None,
        text: text.into(),
        references: refs,
    }
}

fn sales_breakdown_app() -> Element {
    use rv2_kit::blocks::sales_metrics_panel::SalesMetricsPanel;
    rsx! {
        SalesMetricsPanel {
            metric_cards: vec![],
            periods: vec![],
            trend_series: vec![],
            top_products: vec![
                Ranked { id: "p1".into(), name: "Team plan".into(), value: 21_400.0 },
                Ranked { id: "p2".into(), name: "Starter".into(), value: 9_800.0 },
            ],
            channels: vec![Ranked { id: "c1".into(), name: "Direct".into(), value: 18_000.0 }],
        }
    }
}
