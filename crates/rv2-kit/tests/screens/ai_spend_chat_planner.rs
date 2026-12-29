use crate::common::render;
use crate::domains;
use dioxus::prelude::*;
use rv2_kit::components::grounded_reply::SourceEntry;
use rv2_kit::screens::ai_spend_chat_planner::{
    AiSpendChatPlanner, Answer, Chart, FORECAST_MONTHS, Lever, LeverKind, Metric, SplitGroup,
    SplitPart, Turn, forecast, group_total, lever_saving, plan_snapshot, planned, range_step,
    saving_words, split_bar_px, split_part_names, total_savings,
};

fn part(name: &str, dollars: f64) -> SplitPart {
    SplitPart {
        entry_name: name.into(),
        value_dollars: dollars,
    }
}

fn rest_groups() -> Vec<SplitGroup> {
    vec![
        SplitGroup {
            entry_name: "Atlas".into(),
            parts: vec![part("Large", 2400.0), part("Small", 1100.0)],
        },
        SplitGroup {
            entry_name: "Nimbus".into(),
            parts: vec![
                part("Large", 1800.0),
                part("Mid", 900.0),
                part("Small", 600.0),
            ],
        },
        SplitGroup {
            entry_name: "Quill".into(),
            parts: vec![part("Mid", 1200.0), part("Small", 500.0)],
        },
    ]
}

fn source(id: &str, chip: &str) -> SourceEntry {
    SourceEntry {
        entry_id: id.into(),
        chip_text: chip.into(),
        link_target: None,
        leading_mark: None,
        snippet: None,
    }
}

fn rest_app() -> Element {
    rsx! {
        AiSpendChatPlanner {
            turn_list: vec![
                Turn::Question { id: "q1".into(), text: "Where does the spend go this month?".into() },
                Turn::Answer(Answer {
                    id: "a1".into(),
                    text: "Atlas carries 41 percent of the 8,500 dollars spent this month. Spend is up 15 percent.".into(),
                    metric_cards: vec![
                        Metric { metric_label: "Spend".into(), value: 8500.0, change_percent: Some(15.0) },
                        Metric { metric_label: "Requests".into(), value: 152000.0, change_percent: Some(-2.0) },
                        Metric { metric_label: "Cost per 1,000".into(), value: 55.9, change_percent: Some(18.0) },
                    ],
                    chart_block: Some(Chart::Split {
                        title_text: "Spend by provider and model".into(),
                        previous_total: Some(7400.0),
                        groups: rest_groups(),
                    }),
                    caption_text: "Spend this month by provider and model. Click a bar to ask about it.".into(),
                    source_list: vec![source("s1", "Usage export"), source("s2", "Billing ledger")],
                    follow_up_list: vec![
                        "What would batch jobs save?".into(),
                        "Which requests drive the Large model?".into(),
                        "Compare with last month".into(),
                    ],
                }),
            ],
            starter_questions: Vec::new(),
            on_ask: move |_| {},
        }
    }
}

#[test]
fn rest_state_holds_one_question_and_one_answer() {
    let html = render(rest_app);
    assert_eq!(
        html.matches("class=\"kit-spend__bubble\"").count(),
        1,
        "{html}"
    );
    assert_eq!(html.matches("aria-label=\"Answer\"").count(), 1, "{html}");
    assert!(!html.contains("kit-spend__plan"), "{html}");
}

#[test]
fn answer_reads_text_then_cards_then_chart_then_sources_then_chips() {
    let html = render(rest_app);
    let order = [
        "class=\"kit-spend__text\"",
        "class=\"kit-spend__cards\"",
        "class=\"kit-spend__chart\"",
        "class=\"kit-spend__caption\"",
        "class=\"kit-spend__sourcerow\"",
        "class=\"kit-spend__followups\"",
        "class=\"kit-spend__composer\"",
    ];
    let mut last = 0;
    for marker in order {
        let at = html
            .find(marker)
            .unwrap_or_else(|| panic!("missing {marker}: {html}"));
        assert!(at >= last, "{marker} out of order: {html}");
        last = at;
    }
}

#[test]
fn split_chart_draws_three_bars_with_totals_and_segments() {
    let html = render(rest_app);
    assert_eq!(
        html.matches("class=\"kit-spend__bar\"").count(),
        3,
        "{html}"
    );
    assert_eq!(
        html.matches("class=\"kit-spend__bar-total\"").count(),
        3,
        "{html}"
    );
    assert_eq!(
        html.matches("class=\"kit-spend__segment\"").count(),
        7,
        "{html}"
    );
    assert!(html.contains("2,400"), "{html}");
    assert!(html.contains("3,300"), "{html}");
    assert!(html.contains("1,700"), "{html}");
}

#[test]
fn rest_state_has_no_data_table_in_the_thread() {
    let html = render(rest_app);
    assert!(!html.contains("<table"), "{html}");
}

#[test]
fn caption_names_the_bar_click_hint() {
    let html = render(rest_app).to_lowercase();
    assert!(html.contains("click a bar to ask about it"), "{html}");
}

#[test]
fn source_row_has_a_label_two_chips_and_copy_and_feedback_icons() {
    let html = render(rest_app);
    assert_eq!(
        html.matches("class=\"kit-spend__source\"").count(),
        2,
        "{html}"
    );
    assert!(html.contains("Sources"), "{html}");
    for label in ["Copy answer", "Helpful", "Not helpful"] {
        assert!(
            html.contains(&format!("aria-label=\"{label}\"")),
            "{label}: {html}"
        );
    }
}

#[test]
fn follow_up_chips_sit_in_one_row_of_three() {
    let html = render(rest_app);
    assert_eq!(
        html.matches("class=\"kit-spend__chip\"").count(),
        3,
        "{html}"
    );
}

#[test]
fn composer_shows_the_approval_mode_control_and_its_label() {
    let html = render(rest_app);
    assert!(html.contains("kit-pib__policy"), "{html}");
    assert!(html.contains("Confirm each"), "{html}");
}

#[test]
fn metric_cards_sit_in_one_row_of_three_labels() {
    let html = render(rest_app);
    for label in ["Spend", "Requests", "Cost per 1,000"] {
        assert!(html.contains(label), "{label}: {html}");
    }
}

#[test]
fn a_bar_total_is_the_sum_of_its_segments() {
    let groups = rest_groups();
    let totals: Vec<f64> = groups.iter().map(group_total).collect();
    assert_eq!(totals, vec![3500.0, 3300.0, 1700.0]);
    assert_eq!(totals.iter().sum::<f64>(), 8500.0);
}

#[test]
fn tallest_bar_reaches_the_track_and_others_scale_to_it() {
    assert_eq!(split_bar_px(3500.0, 3500.0), 150.0);
    assert_eq!(split_bar_px(1750.0, 3500.0), 75.0);
    assert_eq!(split_bar_px(10.0, 0.0), 0.0);
}

#[test]
fn legend_names_each_model_once_in_first_seen_order() {
    assert_eq!(
        split_part_names(&rest_groups()),
        vec!["Large".to_string(), "Small".to_string(), "Mid".to_string()]
    );
}

#[test]
fn spend_levers_save_their_share_and_the_forecast_follows() {
    let range = Lever {
        id: "batch".into(),
        entry_label: "Batch jobs".into(),
        detail_text: "Run overnight".into(),
        lever_kind: LeverKind::Range,
        monthly_base_dollars: 1200.0,
        max_saving_share: 0.5,
        max_percent: 100.0,
        entry_value: 20.0,
    };
    let switch = Lever {
        id: "cache".into(),
        entry_label: "Cache".into(),
        lever_kind: LeverKind::Switch,
        max_percent: 0.0,
        entry_value: 1.0,
        monthly_base_dollars: 800.0,
        max_saving_share: 0.25,
        ..range.clone()
    };
    let levers = vec![range.clone(), switch.clone()];
    assert!((lever_saving(&range, 20.0) - 1200.0 * 0.5 * 0.2).abs() < 1e-9);
    assert!((lever_saving(&switch, 0.0)).abs() < 1e-9);
    let values = [20.0, 1.0];
    let total = total_savings(&levers, &values);
    let current = 4000.0;
    let baseline = forecast(current, 0.04, FORECAST_MONTHS);
    assert_eq!(baseline.len(), FORECAST_MONTHS);
    let path = planned(&baseline, current, total);
    assert!(path[0] < baseline[0]);
    let off = planned(&baseline, current, total_savings(&levers, &[0.0, 0.0]));
    assert_eq!(off, baseline);
    assert_eq!(range_step(100.0), 5.0);
    assert_eq!(
        saving_words("Batch jobs", 120.0),
        "Batch jobs: 120 dollars a month saved"
    );
    assert!(plan_snapshot(&levers, &values, current).contains("Batch jobs at 20%"));
}

fn spend_app() -> Element {
    rsx! {
        rv2_kit::screens::ai_spend_chat_planner::AiSpendChatPlanner {
            is_empty: true,
            starter_questions: domains(&["Where does the money go?"]),
            on_ask: move |_| {},
        }
    }
}

#[test]
fn spend_planner_empty_state_offers_starters() {
    let html = render(spend_app);
    assert!(html.contains("Where does the money go?"), "{html}");
}

fn plan_answer_app() -> Element {
    use rv2_kit::components::grounded_reply::SourceEntry;
    use rv2_kit::screens::ai_spend_chat_planner::{
        AiSpendChatPlanner, Answer, AskRequest, Chart, Lever, LeverKind, Turn,
    };
    rsx! {
        AiSpendChatPlanner {
            turn_list: vec![Turn::Answer(Answer {
                id: "a".into(),
                text: "Savings come from two levers.".into(),
                metric_cards: vec![],
                chart_block: Some(Chart::Plan {
                    current_monthly: 1000.0,
                    months: 6,
                    growth_rate: 0.0,
                    lever_list: vec![Lever {
                        id: "cache".into(),
                        entry_label: "Response cache".into(),
                        detail_text: "Reuse answers to repeated questions.".into(),
                        lever_kind: LeverKind::Switch,
                        monthly_base_dollars: 1000.0,
                        max_saving_share: 0.2,
                        max_percent: 0.0,
                        entry_value: 1.0,
                    }],
                }),
                caption_text: "One lever could save part of the spend.".into(),
                source_list: vec![SourceEntry {
                    entry_id: "s1".into(),
                    chip_text: "Usage export".into(),
                    link_target: None,
                    leading_mark: None,
                    snippet: None,
                }],
                follow_up_list: vec![],
            })],
            on_ask: move |_: AskRequest| {},
        }
    }
}

#[test]
fn plan_switch_is_a_styled_switch_and_totals_state_their_units() {
    let html = render(plan_answer_app);
    assert!(html.contains("kit-spend__switch"), "{html}");
    assert!(html.contains("role=\"switch\""), "{html}");
    assert!(html.contains("800 dollars a month"), "{html}");
    assert_eq!(
        html.matches("class=\"kit-spend__source\"").count(),
        1,
        "{html}"
    );
    assert!(!html.contains("1 sources"), "{html}");
}

#[test]
fn a_question_about_one_point_or_bar_names_a_half_open_range() {
    use rv2_kit::screens::ai_spend_chat_planner::{AskRequest, FocusRange};
    assert_eq!(
        AskRequest::about("Why?".to_string(), 3).focus_range,
        Some(FocusRange { start: 3, end: 4 })
    );
}

#[test]
fn the_forecast_label_names_the_number_of_months() {
    use rv2_kit::screens::ai_spend_chat_planner::forecast_title;
    assert_eq!(forecast_title(6), "Six-month forecast against baseline");
    assert_eq!(forecast_title(12), "12-month forecast against baseline");
}
