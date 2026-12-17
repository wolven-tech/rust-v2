use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn ChatItem() -> Element {
    use rv2_kit::blocks::chart_answer_chat::*;
    let this_period: [f64; 13] = [
        1080.0, 1120.0, 1160.0, 1190.0, 1230.0, 1270.0, 1310.0, 1350.0, 1420.0, 1640.0, 1500.0,
        1480.0, 1520.0,
    ];
    let last_period: [f64; 13] = [
        1000.0, 1020.0, 1040.0, 1060.0, 1080.0, 1100.0, 1120.0, 1150.0, 1170.0, 1190.0, 1210.0,
        1230.0, 1250.0,
    ];
    let trend: Vec<TrendPoint> = this_period
        .iter()
        .zip(last_period.iter())
        .enumerate()
        .map(|(i, (value, last))| TrendPoint {
            x_label: format!("W{}", 27 + i),
            value: *value,
            comparison_value: Some(*last),
        })
        .collect();
    let messages = vec![
        ChatMessage {
            id: "q1".into(),
            role: Role::Person,
            text: Some("How did signups change over the quarter?".into()),
            blocks: vec![],
            failed: false,
        },
        ChatMessage {
            id: "a1".into(),
            role: Role::Assistant,
            text: Some("Signups closed at 18.4k, 11% ahead of last year.".into()),
            blocks: vec![
                AnswerBlock::Figures(vec![
                    Figure {
                        label: "Signups".into(),
                        value: "18.4k".into(),
                        delta_percent: 11.0,
                    },
                    Figure {
                        label: "New MRR".into(),
                        value: "$86K".into(),
                        delta_percent: 9.4,
                    },
                    Figure {
                        label: "Churn".into(),
                        value: "2.4%".into(),
                        delta_percent: -0.6,
                    },
                ]),
                AnswerBlock::Trend {
                    block_id: "t1".into(),
                    series_label: "This period".into(),
                    comparison_label: "Last period".into(),
                    points: trend,
                    hint: Some("Drag across the chart to ask about a span of weeks.".into()),
                },
            ],
            failed: false,
        },
    ];
    let prompts = [
        "Break it down by region",
        "Forecast next quarter",
        "Why did week 36 jump?",
    ]
    .iter()
    .enumerate()
    .map(|(i, label)| Prompt {
        id: format!("p{i}"),
        label: label.to_string(),
    })
    .collect::<Vec<_>>();
    rsx! {
        Item { slug: "chart-answer-chat", name: "ChartAnswerChat",
            div { style: "width: min(100%, 560px); margin: 0 auto;",
                ChartAnswerChat {
                    messages: messages,
                    suggested_prompts: prompts,
                    sources: vec!["CRM".to_string(), "Billing".to_string()],
                    on_ask: move |_: AskSubmit| {},
                }
            }
        }
    }
}
