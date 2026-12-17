use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn CauseAnalysisTreeDemo() -> Element {
    use rv2_kit::components::cause_analysis_tree::{
        Cause, CauseAction, CauseAnalysisTree, CheckState, Evidence, JoinRule,
    };
    let mut last = use_signal(String::new);
    let cause = |id: &str, title: &str, state: CheckState, subs: Vec<Cause>| Cause {
        cause_id: id.into(),
        cause_title: title.into(),
        cause_mark: None,
        file_paths: vec!["src/parser.rs".into()],
        join_rule: JoinRule::All,
        check_state: state,
        verdict_text: Some("Checked against the logs".into()),
        evidence: Some(Evidence {
            evidence_kind: "log".into(),
            evidence_source: Some("ci.log".into()),
            evidence_content: "unexpected EOF at line 42".into(),
        }),
        checked_at: Some(12.0),
        sub_causes: subs,
    };
    let root = cause(
        "root",
        "Build failed",
        CheckState::Open,
        vec![
            cause(
                "c1",
                "Parser rejects input",
                CheckState::Confirmed,
                vec![cause("c1a", "No EOF guard", CheckState::Confirmed, vec![])],
            ),
            cause("c2", "Cache is stale", CheckState::RuledOut, vec![]),
            cause("c3", "Dependency mismatch", CheckState::Checking, vec![]),
            cause("c4", "Fixture file corrupted", CheckState::Open, vec![]),
        ],
    );
    rsx! {
        Item { slug: "cause-analysis-tree", name: "CauseAnalysisTree",
            CauseAnalysisTree {
                failure_node: root,
                failure_detail: Some("exit code 2 in CI".to_string()),
                board_title: "Root cause",
                on_cause_action: move |(c, a): (Cause, CauseAction)| last.set(format!("{a:?} {}", c.cause_id)),
            }
            div { class: "gl-out", "data-out": "cause-analysis-tree", "{last()}" }
        }
    }
}
