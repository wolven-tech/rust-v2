use crate::kit::Item;
use dioxus::prelude::*;
use rv2_kit::screens::agent_spend_overview::{
    AgentSpendOverview, AttentionItem, AttentionKind, Breakdown, EntryKind, TopTask, UsageStats,
};

fn with_change(mut row: Breakdown, change: f64) -> Breakdown {
    row.change_vs_last_month = Some(change);
    row
}

fn breakdown(id: &str, amount: f64) -> Breakdown {
    let weights = [
        0.8, 1.1, 0.9, 1.0, 1.2, 0.7, 0.95, 1.05, 1.0, 0.9, 1.1, 1.0, 0.85, 1.15, 0.95, 1.2, 1.0,
        0.9, 1.05,
    ];
    let weight_total: f64 = weights.iter().sum();
    let tasks = [
        ("Weekly digest", 12, 0.35),
        ("Invoice sync", 9, 0.25),
        ("Lead scoring", 7, 0.2),
        ("Churn report", 4, 0.2),
    ];
    Breakdown {
        id: id.into(),
        entry_name: id.into(),
        amount,
        change_vs_last_month: Some(12.0),
        daily_costs: weights.iter().map(|w| amount * w / weight_total).collect(),
        top_tasks: tasks
            .iter()
            .map(|(title, runs, share)| TopTask {
                entry_title: (*title).into(),
                run_count: *runs,
                cost: amount * share,
            })
            .collect(),
    }
}

#[component]
pub fn AgentSpendOverviewDemo() -> Element {
    let mut last = use_signal(|| "no callback yet".to_string());
    let mut daily = use_signal(|| {
        vec![
            13.1, 14.8, 12.6, 15.3, 14.2, 13.9, 11.4, 16.8, 14.5, 13.7, 15.0, 12.2, 14.9, 13.3,
            12.8, 17.1, 14.0, 13.6, 17.2,
        ]
    });
    let mut projects = use_signal(|| {
        vec![
            with_change(breakdown("Harbor", 118.4), 12.0),
            with_change(breakdown("Dune", 82.1), -4.0),
            with_change(breakdown("Fern", 46.3), 6.0),
            with_change(breakdown("Internal", 23.6), -3.0),
        ]
    });
    let mut models = use_signal(|| {
        vec![
            with_change(breakdown("Opus", 124.8), 15.0),
            with_change(breakdown("Sonnet", 96.4), -2.0),
            with_change(breakdown("Haiku", 31.2), 3.5),
            with_change(breakdown("Embeddings", 18.0), -30.0),
        ]
    });
    let add_spend = move |_| {
        daily.with_mut(|costs| {
            if let Some(day) = costs.last_mut() {
                *day += 30.0;
            }
        });
        projects.with_mut(|list| {
            if let Some(row) = list.iter_mut().find(|b| b.id == "Dune") {
                row.amount += 30.0;
            }
        });
        models.with_mut(|list| {
            if let Some(row) = list.iter_mut().find(|b| b.id == "Opus") {
                row.amount += 30.0;
            }
        });
        last.set("spend +30 on Dune and Opus".to_string());
    };
    rsx! {
        Item { slug: "agent-spend-overview", name: "AgentSpendOverview",
            button {
                r#type: "button",
                class: "gl-btn",
                onclick: add_spend,
                "Add $30 of spend"
            }
            div { style: "height: 720px;",
                AgentSpendOverview {
                    month_label: "November 2026",
                    currency_code: "USD",
                    daily_costs: daily(),
                    days_in_month: 30,
                    budget_amount: Some(500.0),
                    project_breakdown: projects(),
                    model_breakdown: models(),
                    attention_items: vec![
                        AttentionItem { id: "a1".into(), item_kind: AttentionKind::Spike, text: "Harbor spent 3x its usual on Tuesday".into(), detail_text: Some("Opus runs".into()) },
                        AttentionItem { id: "a2".into(), item_kind: AttentionKind::Jump, text: "Fern cost up 21% this week".into(), detail_text: Some("Two new agents added on 9 November".into()) },
                        AttentionItem { id: "a3".into(), item_kind: AttentionKind::Budget, text: "Internal has used 5% of its share".into(), detail_text: Some("Share of the $500 budget".into()) },
                    ],
                    usage_stats: Some(UsageStats { task_count: Some(186), run_count: Some(1284), token_count: Some(48_200_000) }),
                    on_select: move |(kind, id): (EntryKind, String)| last.set(format!("select {kind:?} {id}")),
                    on_open_item: move |item: AttentionItem| last.set(format!("open {}", item.id)),
                }
            }
            div { class: "gl-out", "data-out": "agent-spend-overview", "{last()}" }
        }
        Item { slug: "agent-spend-overview-empty", name: "AgentSpendOverview (empty)",
            div { style: "height: 640px; overflow: auto;",
                AgentSpendOverview { month_label: "November 2026", currency_code: "USD", is_empty: true }
            }
        }
        Item { slug: "agent-spend-overview-loading", name: "AgentSpendOverview (loading)",
            div { style: "height: 640px; overflow: auto;",
                AgentSpendOverview { month_label: "November 2026", currency_code: "USD", is_loading: true }
            }
        }
    }
}
