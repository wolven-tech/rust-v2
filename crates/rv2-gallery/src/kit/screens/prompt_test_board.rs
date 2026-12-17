use crate::kit::Item;
use crate::kit::screens::{Mode, ModePick};
use dioxus::prelude::*;
use rv2_kit::screens::prompt_test_board::{
    Account as PromptAccount, CaseStatus, ChangeKind, KeyFigure, PassPoint, PromptTestBoard,
    ProposedChange, TestCase, Trend, Version,
};

#[component]
pub fn PromptTestBoardDemo() -> Element {
    let mode = use_signal(|| Mode::Data);
    let mut last = use_signal(|| "no action yet".to_string());
    let mut running = use_signal(|| false);
    let loading = mode() == Mode::Loading;
    let empty = mode() == Mode::Empty;
    rsx! {
        Item { slug: "prompt-test-board", name: "PromptTestBoard",
            ModePick { slug: "prompt-test-board", mode, last: last() }
            div { style: "height: 980px; overflow: hidden; border: 1px solid var(--kit-rule-soft);",
                PromptTestBoard {
                    account: PromptAccount { name: "Mina Okafor".into(), avatar_url: None },
                    prompt_name: "Support reply",
                    prompt_names: vec!["Support reply".into(), "Refund summary".into()],
                    versions: vec![
                        Version { id: "v1".into(), label: "v1".into(), created_at: "Nov 2".into(), pass_rate: 62.0 },
                        Version { id: "v2".into(), label: "v2".into(), created_at: "Nov 12".into(), pass_rate: 74.0 },
                        Version { id: "v3".into(), label: "v3".into(), created_at: "Nov 19".into(), pass_rate: 81.0 },
                    ],
                    current_version: "v3",
                    model: "Model A",
                    last_run_text: "last run two hours ago",
                    is_loading: loading,
                    is_empty: empty,
                    running: running(),
                    key_figures: vec![
                        KeyFigure { label: "Pass rate".into(), value: "81%".into(), delta: "+7 pts".into(), trend: Trend::Up, good_when: Trend::Up },
                        KeyFigure { label: "Average score".into(), value: "4.2".into(), delta: "+0.3".into(), trend: Trend::Up, good_when: Trend::Up },
                        KeyFigure { label: "Median latency".into(), value: "1.2 s".into(), delta: "−0.3 s".into(), trend: Trend::Down, good_when: Trend::Down },
                        KeyFigure { label: "Cost per 1,000".into(), value: "$2.40".into(), delta: "+$0.20".into(), trend: Trend::Up, good_when: Trend::Down },
                    ],
                    pass_rate_series: vec![
                        PassPoint { version_label: "v1".into(), pass_rate: 62.0 },
                        PassPoint { version_label: "v2".into(), pass_rate: 74.0 },
                        PassPoint { version_label: "v3".into(), pass_rate: 81.0 },
                    ],
                    prompt_text: "Answer the customer in plain English. Be brief and cite the refund policy. Escalate billing disputes to a person.",
                    proposed_changes: vec![
                        ProposedChange { id: "p1".into(), kind: ChangeKind::Replace, before: "Be brief".into(), after: "Be concise".into(), author: "Mina".into() },
                        ProposedChange { id: "p2".into(), kind: ChangeKind::Add, before: String::new(), after: " Use the customer's first name.".into(), author: "Sam".into() },
                    ],
                    test_cases: vec![
                        TestCase { id: "c1".into(), input: "Where is my refund?".into(), expected: "Cites the 5-day window".into(), output: Some("Refunds take up to five days.".into()), score: Some(5.0), max_score: 5.0, latency_ms: Some(820.0), status: CaseStatus::Pass },
                        TestCase { id: "c2".into(), input: "I was charged twice".into(), expected: "Escalates to a person".into(), output: Some("Please check your statement.".into()), score: Some(2.0), max_score: 5.0, latency_ms: Some(1340.0), status: CaseStatus::Partial },
                        TestCase { id: "c3".into(), input: "Cancel my plan".into(), expected: "Explains the cancel steps".into(), output: None, score: Some(0.0), max_score: 5.0, latency_ms: Some(910.0), status: CaseStatus::Fail },
                        TestCase { id: "c4".into(), input: "Change my address".into(), expected: "Asks for the new address".into(), output: Some("Sure, what is the new address?".into()), score: Some(5.0), max_score: 5.0, latency_ms: None, status: CaseStatus::Pass },
                    ],
                    on_run_eval: move |_| {
                        last.set("run evaluation".into());
                        running.set(true);
                        spawn(async move {
                            let _ = document::eval("await new Promise((resolve) => setTimeout(resolve, 1500)); return true;").await;
                            running.set(false);
                        });
                    },
                    on_select_version: move |id: String| last.set(format!("version {id}")),
                    on_accept_change: move |id: String| last.set(format!("accept {id}")),
                    on_reject_change: move |id: String| last.set(format!("reject {id}")),
                    on_accept_all: move |_| last.set("accept all".into()),
                    on_reject_all: move |_| last.set("reject all".into()),
                    on_add_case: move |_| last.set("add case".into()),
                    on_open_case: move |id: String| last.set(format!("open case {id}")),
                }
            }
        }
    }
}
