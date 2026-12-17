use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn RequestRoutingMapDemo() -> Element {
    use rv2_kit::agents::request_routing_map::{
        Channel, HandlerNode, RequestRoutingMap, RequestRow, RequestState, RequestTag, RouterNode,
    };
    use std::collections::BTreeMap;
    let mut last = use_signal(String::new);
    let router = RouterNode {
        node_key: "router".into(),
        node_label: "Triage".into(),
        model_label: Some("model A".into()),
        reading_text: None,
        model_mark: None,
    };
    let handlers = vec![
        HandlerNode {
            handler_key: "billing".into(),
            handler_label: "Billing".into(),
            model_label: None,
            handler_state: Some("Idle".into()),
            activity_text: None,
            load_count: Some(1),
            queued_request_keys: vec!["r4".into()],
            is_person: false,
            accent_slot: 1,
            handler_mark: None,
            model_mark: None,
        },
        HandlerNode {
            handler_key: "sam".into(),
            handler_label: "Sam".into(),
            model_label: None,
            handler_state: None,
            activity_text: Some("In a meeting".into()),
            load_count: None,
            queued_request_keys: vec![],
            is_person: true,
            accent_slot: 2,
            handler_mark: None,
            model_mark: None,
        },
        HandlerNode {
            handler_key: "ops".into(),
            handler_label: "Ops".into(),
            model_label: Some("model B".into()),
            handler_state: Some("Working".into()),
            activity_text: Some("Tracing a carrier delay".into()),
            load_count: Some(1),
            queued_request_keys: vec!["r5".into()],
            is_person: false,
            accent_slot: 3,
            handler_mark: None,
            model_mark: None,
        },
        HandlerNode {
            handler_key: "support".into(),
            handler_label: "Support".into(),
            model_label: None,
            handler_state: Some("Idle".into()),
            activity_text: None,
            load_count: None,
            queued_request_keys: vec![],
            is_person: false,
            accent_slot: 5,
            handler_mark: None,
            model_mark: None,
        },
    ];
    let row = |key: &str,
               title: &str,
               channel: Channel,
               state: RequestState,
               assigned: Option<&str>,
               certainty: f64,
               scores: [f64; 4]| {
        RequestRow {
            request_key: key.into(),
            request_title: title.into(),
            sender_label: Some("customer@example.com".into()),
            channel_kind: channel,
            preview_text: Some("Hi, my invoice shows...".into()),
            request_state: state,
            assigned_to_key: assigned.map(|a| a.to_string()),
            certainty_fraction: certainty,
            score_map: BTreeMap::from([
                ("billing".to_string(), scores[0]),
                ("ops".to_string(), scores[1]),
                ("support".to_string(), scores[2]),
                ("sam".to_string(), scores[3]),
            ]),
            reason_text: Some("Mentions invoice".into()),
            tag_list: vec![RequestTag {
                label: "Invoice".into(),
                accent_slot: Some(1),
            }],
        }
    };
    let rows = vec![
        row(
            "r1",
            "Login failing",
            Channel::Ticket,
            RequestState::Incoming,
            None,
            0.0,
            [0.0, 0.0, 0.0, 0.0],
        ),
        row(
            "r3",
            "Partnership inquiry",
            Channel::Phone,
            RequestState::NeedsPerson,
            Some("sam"),
            0.71,
            [0.2, 0.08, 0.12, 0.71],
        ),
        row(
            "r4",
            "Duplicate charge",
            Channel::Mail,
            RequestState::Assigned,
            Some("billing"),
            0.94,
            [0.94, 0.12, 0.2, 0.1],
        ),
        row(
            "r5",
            "Late delivery",
            Channel::TeamChat,
            RequestState::Assigned,
            Some("ops"),
            0.88,
            [0.14, 0.88, 0.18, 0.05],
        ),
    ];
    let mut sorting_rows = rows.clone();
    sorting_rows[0].request_state = RequestState::Sorting;
    sorting_rows[0].certainty_fraction = 0.56;
    let sorting_router = router.clone();
    let sorting_handlers = handlers.clone();
    let mut rows_state = use_signal(|| rows);
    rsx! {
        Item { slug: "request-routing-map", name: "RequestRoutingMap",
            RequestRoutingMap {
                router_node: router,
                handler_nodes: handlers,
                request_rows: rows_state(),
                on_reassign: move |(r, to): (RequestRow, String)| {
                    last.set(format!("reassign {} to {to}", r.request_key));
                    rows_state.with_mut(|list| {
                        for row in list.iter_mut().filter(|row| row.request_key == r.request_key) {
                            row.assigned_to_key = Some(to.clone());
                            row.request_state = RequestState::Assigned;
                        }
                    });
                },
                on_open: move |r: RequestRow| last.set(format!("open {}", r.request_key)),
            }
            div { class: "gl-out", "data-out": "request-routing-map", "{last()}" }
        }
        Item { slug: "request-routing-map-sorting", name: "RequestRoutingMap, while sorting",
            RequestRoutingMap {
                router_node: sorting_router,
                handler_nodes: sorting_handlers,
                request_rows: sorting_rows,
            }
        }
    }
}
