use crate::kit::Item;
use crate::kit::screens::{Mode, ModePick, domains, frame};
use dioxus::prelude::*;
use rv2_kit::components::grounded_reply::SourceEntry;
use rv2_kit::screens::ai_spend_chat_planner::{
    AiSpendChatPlanner, Answer, AskRequest, Chart, Metric, SplitGroup, SplitPart, Turn,
};

#[component]
pub fn SpendDemo() -> Element {
    let mode = use_signal(|| Mode::Data);
    let mut working = use_signal(|| false);
    let mut last = use_signal(|| "none".to_string());
    let groups = vec![
        SplitGroup {
            entry_name: "Atlas".into(),
            parts: vec![
                SplitPart {
                    entry_name: "Large".into(),
                    value_dollars: 2400.0,
                },
                SplitPart {
                    entry_name: "Small".into(),
                    value_dollars: 1100.0,
                },
            ],
        },
        SplitGroup {
            entry_name: "Nimbus".into(),
            parts: vec![
                SplitPart {
                    entry_name: "Large".into(),
                    value_dollars: 1800.0,
                },
                SplitPart {
                    entry_name: "Mid".into(),
                    value_dollars: 900.0,
                },
                SplitPart {
                    entry_name: "Small".into(),
                    value_dollars: 600.0,
                },
            ],
        },
        SplitGroup {
            entry_name: "Quill".into(),
            parts: vec![
                SplitPart {
                    entry_name: "Mid".into(),
                    value_dollars: 1200.0,
                },
                SplitPart {
                    entry_name: "Small".into(),
                    value_dollars: 500.0,
                },
            ],
        },
    ];
    let answers = vec![
        Turn::Question {
            id: "q1".into(),
            text: "Where does the spend go this month?".into(),
        },
        Turn::Answer(Answer {
            id: "a1".into(),
            text: "Atlas carries 41 percent of the 8,500 dollars spent this month, and its Large model is the biggest single line. Spend is up 15 percent on last month.".into(),
            metric_cards: vec![
                Metric {
                    metric_label: "Spend".into(),
                    value: 8500.0,
                    change_percent: Some(15.0),
                },
                Metric {
                    metric_label: "Requests".into(),
                    value: 152000.0,
                    change_percent: Some(-2.0),
                },
                Metric {
                    metric_label: "Cost per 1,000".into(),
                    value: 55.9,
                    change_percent: Some(18.0),
                },
            ],
            chart_block: Some(Chart::Split {
                title_text: "Spend by provider and model".into(),
                previous_total: Some(7400.0),
                groups,
            }),
            caption_text: "Spend this month by provider and model. Click a bar to ask about it.".into(),
            source_list: vec![
                SourceEntry {
                    entry_id: "s1".into(),
                    chip_text: "Usage export".into(),
                    link_target: None,
                    leading_mark: None,
                    snippet: Some("Monthly totals by model.".into()),
                },
                SourceEntry {
                    entry_id: "s2".into(),
                    chip_text: "Billing ledger".into(),
                    link_target: None,
                    leading_mark: None,
                    snippet: Some("Invoices for each provider.".into()),
                },
            ],
            follow_up_list: vec![
                "What would batch jobs save?".into(),
                "Which requests drive the Large model?".into(),
                "Compare with last month".into(),
            ],
        }),
    ];
    rsx! {
        Item { slug: "ai-spend-chat-planner", name: "AiSpendChatPlanner",
            div { class: "gl-row",
                ModePick { slug: "ai-spend-chat-planner", mode, last: last() }
                button { r#type: "button", "aria-pressed": "{working()}", onclick: move |_| working.toggle(), "Working" }
            }
            {frame(1000, rsx! {
                AiSpendChatPlanner {
                    turn_list: answers,
                    is_loading: mode() == Mode::Loading,
                    is_empty: mode() == Mode::Empty,
                    is_working: working(),
                    starter_questions: domains(&["Which provider costs the most?", "What would batch jobs save?"]),
                    on_ask: move |req: AskRequest| last.set(format!("ask: {}", req.question)),
                }
            })}
        }
    }
}
