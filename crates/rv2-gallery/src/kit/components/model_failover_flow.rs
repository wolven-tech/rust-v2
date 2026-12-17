use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn ModelFailoverFlowDemo() -> Element {
    use rv2_kit::components::model_failover_flow::{Attempt, AttemptState, End, ModelFailoverFlow};
    let mut last = use_signal(String::new);
    let attempt = |id: &str, model: &str, state: AttemptState, err: Option<&str>| Attempt {
        attempt_id: id.into(),
        model_name: model.into(),
        provider_name: "Provider".into(),
        attempt_state: state,
        duration: Some(1_300.0),
        attempt_cost: Some(0.02),
        error_text: err.map(|e| e.to_string()),
    };
    rsx! {
        Item { slug: "model-failover-flow", name: "ModelFailoverFlow",
            ModelFailoverFlow {
                attempt_list: vec![
                    attempt("a1", "Model A", AttemptState::Failed, Some("429 rate limited")),
                    attempt("a2", "Model B", AttemptState::InProgress, None),
                    attempt("a3", "Model C", AttemptState::Queued, None),
                    Attempt { attempt_cost: None, ..attempt("a4", "Model D", AttemptState::Queued, None) },
                ],
                heading_text: "Reply request",
                routing_label: Some("Primary then fallback".to_string()),
                origin_node: Some(End { node_name: "Request".into(), node_mark: None, node_text: Some("User asked".into()), node_details: vec![] }),
                result_node: Some(End { node_name: "Reply".into(), node_mark: None, node_text: Some("Delivered".into()), node_details: vec!["Model B".into()] }),
                elapsed_ms: Some(2_600.0),
                on_retry: move |_| last.set("retry".into()),
            }
            div { class: "gl-out", "data-out": "model-failover-flow", "{last()}" }
        }
        Item { slug: "model-failover-flow-exhausted", name: "ModelFailoverFlow (exhausted)",
            ModelFailoverFlow {
                attempt_list: vec![
                    attempt("e1", "Model A", AttemptState::Failed, Some("429 rate limited")),
                    attempt("e2", "Model B", AttemptState::Failed, Some("503 unavailable")),
                    attempt("e3", "Model C", AttemptState::Failed, Some("Timed out")),
                ],
                heading_text: "Reply request",
                routing_label: Some("Primary then fallback".to_string()),
                origin_node: Some(End { node_name: "Request".into(), node_mark: None, node_text: Some("User asked".into()), node_details: vec![] }),
                result_node: Some(End { node_name: "Reply".into(), node_mark: None, node_text: None, node_details: vec![] }),
                elapsed_ms: Some(9_400.0),
                on_retry: move |_| last.set("retry".into()),
            }
            div { class: "gl-out", "data-out": "model-failover-flow-exhausted", "{last()}" }
        }
    }
}
