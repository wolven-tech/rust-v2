use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn TrafficSplitRouterDemo() -> Element {
    use rv2_kit::components::traffic_split_router::{
        Fallback, Policy, Route, Strategy, TrafficSplitRouter,
    };
    let mut last = use_signal(String::new);
    let routes = vec![
        Route {
            route_id: "fast".into(),
            route_name: "Fast model".into(),
            route_provider: Some("Provider A".into()),
            route_mark: None,
            route_tone: None,
            cost_per_1k: 0.4,
            p95_seconds: 1.2,
        },
        Route {
            route_id: "deep".into(),
            route_name: "Deep model".into(),
            route_provider: Some("Provider B".into()),
            route_mark: None,
            route_tone: None,
            cost_per_1k: 1.9,
            p95_seconds: 4.8,
        },
        Route {
            route_id: "batch".into(),
            route_name: "Batch model".into(),
            route_provider: Some("Provider C".into()),
            route_mark: None,
            route_tone: None,
            cost_per_1k: 0.2,
            p95_seconds: 9.5,
        },
        Route {
            route_id: "edge".into(),
            route_name: "Edge model".into(),
            route_provider: Some("Provider D".into()),
            route_mark: None,
            route_tone: None,
            cost_per_1k: 0.6,
            p95_seconds: 2.1,
        },
    ];
    let strategies = vec![
        Strategy {
            strategy_id: "even".into(),
            strategy_label: "Even".into(),
            share_map: vec![
                ("fast".into(), 25.0),
                ("deep".into(), 25.0),
                ("batch".into(), 25.0),
                ("edge".into(), 25.0),
            ],
        },
        Strategy {
            strategy_id: "cost".into(),
            strategy_label: "Lowest cost".into(),
            share_map: vec![
                ("fast".into(), 20.0),
                ("deep".into(), 0.0),
                ("batch".into(), 60.0),
                ("edge".into(), 20.0),
            ],
        },
        Strategy {
            strategy_id: "latency".into(),
            strategy_label: "Lowest latency".into(),
            share_map: vec![
                ("fast".into(), 70.0),
                ("deep".into(), 0.0),
                ("batch".into(), 0.0),
                ("edge".into(), 30.0),
            ],
        },
    ];
    let live = Policy {
        active_strategy: "even".into(),
        fallback: Fallback {
            enabled: true,
            from_route_id: Some("fast".into()),
            to_route_id: Some("deep".into()),
        },
    };
    let draft = Policy {
        active_strategy: "cost".into(),
        fallback: live.fallback.clone(),
    };
    rsx! {
        Item { slug: "traffic-split-router", name: "TrafficSplitRouter",
            TrafficSplitRouter {
                route_list: routes,
                strategy_list: strategies,
                live_policy: live.clone(),
                initial_draft: Some(draft),
                policy_revision: 7,
                environment_label: "Production",
                on_draft_change: move |p: Policy| last.set(format!("draft {}", p.active_strategy)),
                on_deploy: move |p: Policy| last.set(format!("deploy {}", p.active_strategy)),
            }
            div { class: "gl-out", "data-out": "traffic-split-router", "{last()}" }
        }
    }
}
