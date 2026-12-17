use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::agent_spend_overview::{
    AgentSpendOverview, AttentionItem, AttentionKind, Breakdown, BudgetState, UsageStats,
    actual_series, change_words, cumulative, forecast, forecast_series, format_money,
    hero_sentence, share_pct, sorted_by_amount,
};

const DAILY: [f64; 19] = [
    13.1, 14.8, 12.6, 15.3, 14.2, 13.9, 11.4, 16.8, 14.5, 13.7, 15.0, 12.2, 14.9, 13.3, 12.8, 17.1,
    14.0, 13.6, 17.2,
];

fn row(id: &str, amount: f64, change: f64) -> Breakdown {
    Breakdown {
        id: id.to_string(),
        entry_name: id.to_string(),
        amount,
        change_vs_last_month: Some(change),
        daily_costs: vec![],
        top_tasks: vec![],
    }
}

fn rest_app() -> Element {
    rsx! {
        AgentSpendOverview {
            month_label: "November 2026",
            currency_code: "USD",
            daily_costs: DAILY.to_vec(),
            days_in_month: 30,
            budget_amount: Some(500.0),
            project_breakdown: vec![
                row("Harbor", 118.4, 12.0),
                row("Dune", 82.1, -4.0),
                row("Fern", 46.3, 6.0),
                row("Internal", 23.6, -3.0),
            ],
            model_breakdown: vec![
                row("Opus", 124.8, 15.0),
                row("Sonnet", 96.4, -2.0),
                row("Haiku", 31.2, 3.5),
                row("Embeddings", 18.0, -30.0),
            ],
            attention_items: vec![
                AttentionItem { id: "a1".to_string(), item_kind: AttentionKind::Spike, text: "Spike".to_string(), detail_text: Some("detail".to_string()) },
                AttentionItem { id: "a2".to_string(), item_kind: AttentionKind::Jump, text: "Jump".to_string(), detail_text: Some("detail".to_string()) },
                AttentionItem { id: "a3".to_string(), item_kind: AttentionKind::Budget, text: "Budget".to_string(), detail_text: Some("detail".to_string()) },
            ],
            usage_stats: Some(UsageStats { task_count: Some(186), run_count: Some(1284), token_count: Some(48_200_000) }),
        }
    }
}

#[test]
fn month_is_under_budget_at_rest_so_the_sentence_names_no_passed_day() {
    let total: f64 = DAILY.iter().sum();
    let fc = forecast(&DAILY, 30, Some(500.0));
    assert!(total < 500.0);
    let sentence = hero_sentence(&fc, Some(500.0), "USD");
    assert!(sentence.starts_with("On pace for"), "{sentence}");
    assert!(sentence.contains("under the"), "{sentence}");
    assert!(!sentence.contains("day"));
}

#[test]
fn breakdown_rows_sort_descending_and_each_change_has_a_sign_word() {
    let rows = vec![
        row("a", 10.0, 1.0),
        row("b", 30.0, -2.0),
        row("c", 20.0, 0.0),
    ];
    let sorted: Vec<String> = sorted_by_amount(&rows).into_iter().map(|r| r.id).collect();
    assert_eq!(sorted, vec!["b", "c", "a"]);
    assert!(change_words(8.0).starts_with("up"));
    assert!(change_words(-4.5).starts_with("down"));
    assert_eq!(change_words(0.0), "no change");
}

#[test]
fn worth_a_look_at_rest_shows_three_items_each_with_an_open_button() {
    let html = render(rest_app);
    assert_eq!(html.matches("class=\"kit-aso__open\"").count(), 3);
    assert_eq!(html.matches("class=\"kit-aso__item\"").count(), 3);
}

#[test]
fn chart_labels_never_read_no_data_when_the_chart_has_values() {
    let html = render(rest_app);
    assert!(!html.contains("No data"));
}

fn breakdown(id: &str, amount: f64) -> Breakdown {
    Breakdown {
        id: id.to_string(),
        entry_name: id.to_string(),
        amount,
        change_vs_last_month: Some(12.0),
        daily_costs: vec![amount / 4.0; 4],
        top_tasks: vec![],
    }
}

#[test]
fn money_formats_with_symbol_grouping_and_two_decimals() {
    assert_eq!(format_money(1234.5, "USD"), "$1,234.50");
    assert_eq!(format_money(7.0, "CHF"), "7.00 CHF");
}

#[test]
fn cumulative_total_is_the_sum_of_daily_costs() {
    let daily = [12.0, 8.5, 4.25];
    assert_eq!(cumulative(&daily).last().copied(), Some(24.75));
}

#[test]
fn forecast_starts_at_the_last_actual_day_and_follows_average_pace() {
    let daily = [10.0, 20.0];
    let series = forecast_series(&daily, 5);
    assert_eq!(series[0], None);
    assert_eq!(series[1], Some(30.0));
    assert_eq!(series[2], Some(45.0));
    assert_eq!(series[4], Some(75.0));
    assert_eq!(actual_series(&daily, 5)[2], None);
}

#[test]
fn forecast_names_the_day_the_budget_is_passed_at_current_pace() {
    let daily = [10.0, 10.0, 10.0];
    let fc = forecast(&daily, 30, Some(100.0));
    assert_eq!(fc.budget_state, BudgetState::Under);
    assert_eq!(fc.budget_day, Some(10));
    assert_eq!(
        hero_sentence(&fc, Some(100.0), "USD"),
        "At this pace the budget of $100.00 is passed on day 10."
    );
}

#[test]
fn over_budget_sentence_names_the_day_it_was_passed() {
    let daily = [30.0, 30.0, 30.0];
    let fc = forecast(&daily, 30, Some(50.0));
    assert_eq!(fc.budget_state, BudgetState::Over);
    assert_eq!(fc.budget_day, Some(2));
    assert!(hero_sentence(&fc, Some(50.0), "USD").contains("passed on day 2"));
}

#[test]
fn no_budget_gives_a_forecast_sentence_and_no_budget_state() {
    let fc = forecast(&[10.0, 10.0], 10, None);
    assert_eq!(fc.budget_state, BudgetState::None);
    assert_eq!(
        hero_sentence(&fc, None, "USD"),
        "On pace for $100.00 by month end."
    );
}

#[test]
fn lists_sort_by_amount_descending_and_shares_sum_to_one_hundred() {
    let rows = vec![
        breakdown("a", 10.0),
        breakdown("b", 30.0),
        breakdown("c", 60.0),
    ];
    let sorted = sorted_by_amount(&rows);
    assert_eq!(sorted[0].id, "c");
    let total: f64 = rows.iter().map(|r| r.amount).sum();
    let shares: f64 = rows.iter().map(|r| share_pct(r.amount, total)).sum();
    assert!((shares - 100.0).abs() < 1e-9);
}

#[test]
fn change_is_stated_in_words_with_direction() {
    assert_eq!(change_words(12.4), "up 12%");
    assert_eq!(change_words(-4.0), "down 4%");
    assert_eq!(change_words(0.0), "no change");
}

fn spend_app() -> Element {
    rsx! {
        AgentSpendOverview {
            month_label: "November 2026",
            currency_code: "USD",
            daily_costs: vec![12.0, 9.0, 14.0, 8.0],
            days_in_month: 30,
            budget_amount: Some(400.0),
            project_breakdown: vec![breakdown("Support", 30.0), breakdown("Research", 50.0)],
            model_breakdown: vec![breakdown("Haiku", 20.0), breakdown("Opus", 60.0)],
            attention_items: vec![AttentionItem {
                id: "a1".to_string(),
                item_kind: AttentionKind::Spike,
                text: "Research spent 3x its usual".to_string(),
                detail_text: None,
            }],
        }
    }
}

fn spend_empty_app() -> Element {
    rsx! {
        AgentSpendOverview {
            month_label: "November 2026",
            currency_code: "USD",
            is_empty: true,
        }
    }
}

#[test]
fn spend_overview_renders_hero_lists_and_attention() {
    let html = render(spend_app);
    assert!(html.contains("$43.00"));
    assert!(html.contains("aria-label=\"Projects\""));
    assert!(html.contains("aria-label=\"Worth a look\""));
    assert!(html.contains("Research spent 3x its usual"));
    assert!(!html.contains("role=\"progressbar\""));
    assert!(html.contains("% of budget"));
}

#[test]
fn spend_overview_empty_hides_lists() {
    let html = render(spend_empty_app);
    assert!(html.contains("No spend yet"));
    assert!(!html.contains("aria-label=\"Projects\""));
}
