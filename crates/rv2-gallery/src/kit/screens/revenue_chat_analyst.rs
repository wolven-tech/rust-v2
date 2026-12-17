use crate::kit::Item;
use crate::kit::screens::{Mode, ModePick};
use dioxus::prelude::*;
use rv2_kit::screens::revenue_chat_analyst::{
    AnswerBody, ChartBlock, FocusRange, MetricCard, RevenueChatAnalyst, SplitGroup, SplitPart, Turn,
};

#[component]
pub fn RevenueChatAnalystDemo() -> Element {
    let mode = use_signal(|| Mode::Data);
    let mut last = use_signal(|| "no action yet".to_string());
    let loading = mode() == Mode::Loading;
    let empty = mode() == Mode::Empty;
    let this_year = vec![
        4.6, 4.9, 4.8, 5.2, 5.1, 5.3, 5.6, 5.5, 5.9, 5.8, 6.2, 6.1, 6.4,
    ];
    let last_year = vec![
        4.2, 4.4, 4.4, 4.7, 4.5, 4.8, 4.9, 5.0, 5.1, 5.0, 5.3, 5.2, 5.4,
    ];
    let total = this_year.iter().sum::<f64>() * 1000.0;
    let prior_total = last_year.iter().sum::<f64>() * 1000.0;
    let change = (total / prior_total - 1.0) * 100.0;
    let weeks: Vec<String> = (1..=13).map(|w| format!("Wk {w}")).collect();
    rsx! {
        Item { slug: "revenue-chat-analyst", name: "RevenueChatAnalyst",
            ModePick { slug: "revenue-chat-analyst", mode, last: last() }
            div { style: "height: 920px; overflow: hidden; border: 1px solid var(--kit-rule-soft);",
                RevenueChatAnalyst {
                    chat_list: vec!["Q4 revenue".into(), "Refund review".into()],
                    is_loading: loading,
                    is_empty: empty,
                    turn_list: vec![
                        Turn::Question { id: "q1".into(), text: "How did revenue move over the last 13 weeks?".into(), quoted_focus: None },
                        Turn::Answer {
                            id: "a1".into(),
                            body: AnswerBody {
                                text: format!("Revenue reached {total:.0} over 13 weeks, {change:.1}% above the same weeks last year. The gain held after the price change in week 9."),
                                metric_cards: vec![
                                    MetricCard { entry_label: "Revenue, 13 weeks".into(), value: total, change_text: Some(format!("+{change:.1}% vs last year")) },
                                    MetricCard { entry_label: "Orders".into(), value: 412.0, change_text: Some("−3.1%".into()) },
                                    MetricCard { entry_label: "Weekly average".into(), value: total / 13.0, change_text: Some("+2.4%".into()) },
                                ],
                                chart_block: Some(ChartBlock::Trend {
                                    category_labels: weeks,
                                    current_values: this_year,
                                    previous_values: last_year,
                                    marked_point: Some(8),
                                }),
                                caption_text: Some("Weekly revenue in thousands, this year against last year.".into()),
                                source_list: vec!["Ledger".into(), "Payments".into()],
                                follow_up_list: Vec::new(),
                            },
                        },
                        Turn::Question { id: "q2".into(), text: "Split that by region.".into(), quoted_focus: None },
                        Turn::Answer {
                            id: "a2".into(),
                            body: AnswerBody {
                                text: "EMEA carries the most growth, 31,000 of 65,000 this quarter. Web is the largest channel in every region.".into(),
                                metric_cards: Vec::new(),
                                chart_block: Some(ChartBlock::Split {
                                    title_text: "Revenue by region and channel, this quarter".into(),
                                    previous_total: Some(58000.0),
                                    groups: vec![
                                        SplitGroup { entry_name: "EMEA".into(), parts: vec![SplitPart { entry_name: "Web".into(), entry_value: 18000.0 }, SplitPart { entry_name: "Partners".into(), entry_value: 9000.0 }, SplitPart { entry_name: "Direct".into(), entry_value: 4000.0 }] },
                                        SplitGroup { entry_name: "Americas".into(), parts: vec![SplitPart { entry_name: "Web".into(), entry_value: 12000.0 }, SplitPart { entry_name: "Partners".into(), entry_value: 4000.0 }, SplitPart { entry_name: "Direct".into(), entry_value: 3000.0 }] },
                                        SplitGroup { entry_name: "APAC".into(), parts: vec![SplitPart { entry_name: "Web".into(), entry_value: 6000.0 }, SplitPart { entry_name: "Partners".into(), entry_value: 2400.0 }, SplitPart { entry_name: "Direct".into(), entry_value: 1600.0 }] },
                                        SplitGroup { entry_name: "LATAM".into(), parts: vec![SplitPart { entry_name: "Web".into(), entry_value: 3000.0 }, SplitPart { entry_name: "Partners".into(), entry_value: 1200.0 }, SplitPart { entry_name: "Direct".into(), entry_value: 800.0 }] },
                                    ],
                                }),
                                caption_text: Some("Each column adds its three channels, in dollars.".into()),
                                source_list: Vec::new(),
                                follow_up_list: vec!["Show Americas only".into(), "Compare with last year".into(), "Which channel grew most?".into()],
                            },
                        },
                    ],
                    starter_questions: vec!["How did revenue change this quarter?".into(), "Which region grew fastest?".into(), "What will next month look like?".into()],
                    on_ask: move |(question, _focus): (String, Option<FocusRange>)| last.set(format!("ask {question}")),
                    on_navigate: move |label: String| last.set(format!("navigate {label}")),
                }
            }
        }
    }
}
