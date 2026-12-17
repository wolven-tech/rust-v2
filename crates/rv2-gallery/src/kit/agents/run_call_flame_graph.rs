use dioxus::prelude::*;
use rv2_kit::agents::run_call_flame_graph::{
    FlameKind, FlameNode, FlameStatus, Metric, RunCallFlameGraph,
};

/// Our own sample: a nightly publish run with three agents, one failed render that
/// the drafting agent retries. Open-ended blocks take the clock while `live`.
fn nightly_publish(live: bool, retried: bool) -> FlameNode {
    let tail = |end: f64| if live { None } else { Some(end) };
    let mut drafting_calls = vec![
        mark(
            FlameNode::new("draft-llm-1", "Quill-2", FlameKind::Llm, 18_500.0)
                .ends_at(40_000.0)
                .model("Quill-2")
                .spend(9_800.0, 0.098),
            "Q",
        ),
        mark(
            FlameNode::new("draft-llm-2", "Quill-2", FlameKind::Llm, 41_200.0)
                .ends_at(60_000.0)
                .model("Quill-2")
                .spend(14_300.0, 0.143),
            "Q",
        ),
        FlameNode::new("draft-render-1", "render_pdf", FlameKind::Tool, 60_100.0)
            .ends_at(74_000.0)
            .tool("render_pdf")
            .status(FlameStatus::Failed)
            .error("renderer timed out after 13.9 s"),
        FlameNode::new("draft-render-2", "render_pdf", FlameKind::Tool, 74_200.0)
            .ends_at(88_000.0)
            .tool("render_pdf")
            .detail("second attempt, same input"),
        mark(
            FlameNode::new("draft-llm-3", "Quill-2", FlameKind::Llm, 74_500.0)
                .ends_at(89_000.0)
                .model("Quill-2")
                .spend(6_900.0, 0.069),
            "Q",
        ),
    ];
    if retried {
        drafting_calls.push(
            FlameNode::new("draft-render-3", "render_pdf", FlameKind::Tool, 88_200.0)
                .ends_at(89_600.0)
                .tool("render_pdf")
                .detail("retry requested from the card"),
        );
    }
    let scope = FlameNode::new("scope", "Scope Agent", FlameKind::Agent, 0.0)
        .ends_at(18_000.0)
        .with_children(vec![
            mark(
                FlameNode::new("scope-llm", "Atlas-7", FlameKind::Llm, 500.0)
                    .ends_at(9_000.0)
                    .model("Atlas-7")
                    .spend(2_100.0, 0.021),
                "A",
            ),
            FlameNode::new("scope-index", "index_scan", FlameKind::Tool, 9_200.0)
                .ends_at(14_000.0)
                .tool("index_scan")
                .detail("walks the release manifest"),
        ]);
    let drafting = FlameNode::new("drafting", "Drafting Agent", FlameKind::Agent, 18_000.0)
        .ends_at(90_000.0)
        .with_children(drafting_calls);
    let review = FlameNode::new("review", "Review Agent", FlameKind::Agent, 88_500.0)
        .with_children(vec![mark(
            FlameNode::new("review-llm", "Quill-2", FlameKind::Llm, 89_000.0)
                .model("Quill-2")
                .spend(900.0, 0.009),
            "Q",
        )]);
    let review = match tail(96_000.0) {
        Some(end) => review.ends_at(end),
        None => review,
    };
    let root = FlameNode::new("root", "Release Coordinator", FlameKind::Agent, 0.0)
        .with_children(vec![scope, drafting, review]);
    match tail(96_000.0) {
        Some(end) => root.ends_at(end),
        None => root,
    }
}

fn mark(mut node: FlameNode, letter: &'static str) -> FlameNode {
    node.icon = Some(rsx! {
        span { class: "kit-rfg__mark", "aria-hidden": "true", "{letter}" }
    });
    node
}

#[component]
pub fn RunCallFlameGraphDemo() -> Element {
    let mut last = use_signal(String::new);
    let mut live = use_signal(|| false);
    let mut clock = use_signal(|| 96_000.0_f64);
    let mut retried = use_signal(|| false);
    let mut query = use_signal(String::new);

    let root = nightly_publish(live(), retried());

    rsx! {
        div {
            RunCallFlameGraph {
                root: root,
                title: "Nightly Publish",
                now: clock(),
                query: query(),
                on_query_change: move |text: String| {
                    last.set(format!("search {text}"));
                    query.set(text);
                },
                on_metric_change: move |metric: Metric| last.set(format!("metric {}", metric.key())),
                on_zoom_change: move |zoom: Option<String>| {
                    last.set(format!("zoom {}", zoom.unwrap_or_else(|| "whole run".to_string())));
                },
                on_retry: move |node: FlameNode| {
                    last.set(format!("retry {}", node.name));
                    retried.set(true);
                },
            }
            div {
                button {
                    r#type: "button",
                    onclick: move |_| live.set(!live()),
                    if live() { "Finish run" } else { "Start run" }
                }
                if live() {
                    button {
                        r#type: "button",
                        onclick: move |_| clock.set(clock() + 4_000.0),
                        "Advance 4 s"
                    }
                }
            }
            p { class: "gl-out", "data-out": "run-call-flame-graph", "{last()}" }
        }
    }
}
