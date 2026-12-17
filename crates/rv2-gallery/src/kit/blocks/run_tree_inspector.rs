use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn RunItem() -> Element {
    use rv2_kit::blocks::run_tree_inspector::*;
    let mut selected = use_signal(|| None::<String>);
    let mut running_secs = use_signal(|| 8.0_f64);
    use_hook(move || {
        spawn(async move {
            loop {
                let _ = document::eval(
                    "await new Promise((resolve) => setTimeout(resolve, 1000)); return true;",
                )
                .await;
                running_secs.with_mut(|s| *s += 1.0);
            }
        });
    });
    let run = RunInfo {
        id: "run-41".into(),
        title: "Ship the spring newsletter".into(),
        status: RunStatus::Running,
        duration_secs: 520.0,
        cost_usd: 0.31,
        token_count: 96_000,
        model_call_count: 4,
        tool_call_count: 6,
    };
    let agent = |id: &str,
                 name: &str,
                 model: &str,
                 parent: Option<&str>,
                 cost: f64,
                 elapsed: f64,
                 faded: bool| RunAgent {
        id: id.into(),
        name: name.into(),
        model_label: model.into(),
        status: RunStatus::Running,
        parent_id: parent.map(Into::into),
        cost_usd: cost,
        elapsed_secs: elapsed,
        current_step: None,
        faded,
    };
    let agents = vec![
        agent(
            "planner",
            "Planner",
            "Large model",
            None,
            0.19,
            520.0,
            false,
        ),
        agent(
            "budget",
            "Budget checker",
            "Small model",
            None,
            0.03,
            520.0,
            false,
        ),
        agent(
            "research",
            "Researcher",
            "Mid model",
            Some("planner"),
            0.09,
            300.0,
            false,
        ),
        agent(
            "writer",
            "Writer",
            "Mid model",
            Some("planner"),
            0.06,
            240.0,
            true,
        ),
    ];
    let call = |id: &str,
                agent: &str,
                kind: CallKind,
                name: &str,
                status: CallStatus,
                secs: f64,
                error: Option<&str>| RunCall {
        id: id.into(),
        agent_id: agent.into(),
        kind,
        name: name.into(),
        status,
        duration_secs: secs,
        error_message: error.map(Into::into),
    };
    let calls = vec![
        call(
            "c1",
            "planner",
            CallKind::Model,
            "Draft the send plan",
            CallStatus::Ok,
            96.0,
            None,
        ),
        call(
            "c2",
            "budget",
            CallKind::Tool,
            "Read the spend limit",
            CallStatus::Ok,
            3.2,
            None,
        ),
        call(
            "c3",
            "research",
            CallKind::Tool,
            "Search price pages",
            CallStatus::Running,
            running_secs(),
            None,
        ),
        call(
            "c4",
            "research",
            CallKind::Tool,
            "Search partner terms",
            CallStatus::Running,
            running_secs(),
            None,
        ),
        call(
            "c5",
            "research",
            CallKind::Tool,
            "Query price history",
            CallStatus::Running,
            running_secs(),
            None,
        ),
        call(
            "c6",
            "writer",
            CallKind::Tool,
            "Read the style guide",
            CallStatus::Running,
            running_secs(),
            None,
        ),
        call(
            "c7",
            "writer",
            CallKind::Tool,
            "Read the price frames",
            CallStatus::Running,
            running_secs(),
            None,
        ),
    ];
    rsx! {
        Item { slug: "run-tree-inspector", name: "RunTreeInspector",
            RunTreeInspector {
                run: run,
                agents: agents,
                calls: calls,
                selected_call_id: selected(),
                on_select_call: move |id: Option<String>| selected.set(id),
            }
        }
    }
}
