use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::agent_spend_overview::{
    AgentSpendOverview, AttentionItem, AttentionKind, Breakdown, BudgetState, TopTask, UsageStats,
    actual_series, axis_days, change_words, chart_top, cumulative, day_x_percent, forecast,
    forecast_series, format_money, format_tokens, hero_sentence, share_pct, sorted_by_amount,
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

fn harbor_breakdown() -> Breakdown {
    let weights = [
        0.8, 1.1, 0.9, 1.0, 1.2, 0.7, 0.95, 1.05, 1.0, 0.9, 1.1, 1.0, 0.85, 1.15, 0.95, 1.2, 1.0,
        0.9, 1.05,
    ];
    let weight_total: f64 = weights.iter().sum();
    Breakdown {
        id: "Harbor".to_string(),
        entry_name: "Harbor".to_string(),
        amount: 118.4,
        change_vs_last_month: Some(12.0),
        daily_costs: weights.iter().map(|w| 118.4 * w / weight_total).collect(),
        top_tasks: vec![
            TopTask {
                entry_title: "Weekly digest".to_string(),
                run_count: 12,
                cost: 41.44,
            },
            TopTask {
                entry_title: "Invoice sync".to_string(),
                run_count: 9,
                cost: 29.6,
            },
            TopTask {
                entry_title: "Lead scoring".to_string(),
                run_count: 7,
                cost: 23.68,
            },
            TopTask {
                entry_title: "Churn report".to_string(),
                run_count: 4,
                cost: 23.68,
            },
        ],
    }
}

fn harbor_rest_app() -> Element {
    let mut projects = vec![
        row("Dune", 82.1, -4.0),
        row("Fern", 46.3, 6.0),
        row("Internal", 23.6, -3.0),
    ];
    projects.insert(0, harbor_breakdown());
    rsx! {
        AgentSpendOverview {
            month_label: "November 2026",
            currency_code: "USD",
            daily_costs: DAILY.to_vec(),
            days_in_month: 30,
            budget_amount: Some(500.0),
            project_breakdown: projects.clone(),
            model_breakdown: vec![
                row("Opus", 124.8, 15.0),
                row("Sonnet", 96.4, -2.0),
                row("Haiku", 31.2, 3.5),
                row("Embeddings", 18.0, -30.0),
            ],
            usage_stats: Some(UsageStats { task_count: Some(186), run_count: Some(1284), token_count: Some(48_200_000) }),
        }
    }
}

#[test]
fn chart_has_nineteen_actual_points_and_a_forecast_from_the_nineteenth_day_to_month_end() {
    let actual = actual_series(&DAILY, 30);
    assert_eq!(actual.iter().filter(|p| p.is_some()).count(), 19);
    let forecast_points = forecast_series(&DAILY, 30);
    assert!(forecast_points[17].is_none());
    assert_eq!(forecast_points[18], actual[18]);
    assert!(forecast_points[29].is_some());
}

#[test]
fn stats_sit_inside_the_hero_in_the_order_tasks_runs_cost_per_task_tokens() {
    let html = render(harbor_rest_app);
    let hero = html.find("kit-aso__hero").expect("hero");
    let stats = html.find("class=\"kit-aso__stats\"").expect("stats");
    let tasks = html.find(">Tasks<").expect("tasks tile");
    let runs = html.find(">Runs<").expect("runs tile");
    let cost = html.find(">Cost per task<").expect("cost per task tile");
    let tokens = html.find(">Tokens<").expect("tokens tile");
    assert!(hero < stats);
    assert!(stats < tasks && tasks < runs && runs < cost && cost < tokens);
}

#[test]
fn tokens_read_in_words_of_magnitude() {
    assert_eq!(format_tokens(48_200_000), "48.2M");
    assert_eq!(format_tokens(1_500), "1.5K");
    assert_eq!(format_tokens(999), "999");
}

#[test]
fn panel_at_rest_opens_on_the_first_project_with_its_facts_and_four_top_tasks() {
    let html = render(harbor_rest_app);
    assert!(html.contains("aria-label=\"Harbor\""));
    assert!(html.contains("Harbor"));
    assert!(html.contains("$118.40 · 44% of the month"));
    assert!(html.contains("up 12% vs last month"));
    let tasks = html.find("class=\"kit-aso__tasks\"").expect("top tasks");
    assert_eq!(html[tasks..].matches("<li").count(), 4);
}

#[test]
fn ranked_card_shows_one_list_behind_a_projects_and_models_switch() {
    let html = render(harbor_rest_app);
    assert_eq!(html.matches("class=\"kit-aso__row\"").count(), 4);
    assert!(html.contains("Harbor, $118.40"));
    assert!(!html.contains("Opus, $124.80"));
    assert!(html.contains("class=\"kit-aso__switch\""));
}

fn topped_row(id: &str, amount: f64, change: f64) -> Breakdown {
    Breakdown {
        id: id.to_string(),
        entry_name: id.to_string(),
        amount,
        change_vs_last_month: Some(change),
        daily_costs: DAILY.iter().map(|d| d * amount / 270.4).collect(),
        top_tasks: vec![
            TopTask {
                entry_title: "Weekly digest".to_string(),
                run_count: 12,
                cost: 41.44,
            },
            TopTask {
                entry_title: "Invoice sync".to_string(),
                run_count: 9,
                cost: 29.6,
            },
            TopTask {
                entry_title: "Lead scoring".to_string(),
                run_count: 7,
                cost: 23.68,
            },
            TopTask {
                entry_title: "Churn report".to_string(),
                run_count: 4,
                cost: 23.68,
            },
        ],
    }
}

fn attention_rest_app() -> Element {
    rsx! {
        AgentSpendOverview {
            month_label: "November 2026",
            currency_code: "USD",
            daily_costs: DAILY.to_vec(),
            days_in_month: 30,
            budget_amount: Some(500.0),
            project_breakdown: vec![
                topped_row("Harbor", 118.4, 12.0),
                topped_row("Dune", 82.1, -4.0),
                topped_row("Fern", 46.3, 6.0),
                topped_row("Internal", 23.6, -3.0),
            ],
            model_breakdown: vec![topped_row("Opus", 124.8, 15.0)],
            attention_items: vec![
                AttentionItem { id: "a1".into(), item_kind: AttentionKind::Spike, text: "Harbor spent 3x its usual on Tuesday".into(), detail_text: Some("Opus runs".into()) },
                AttentionItem { id: "a2".into(), item_kind: AttentionKind::Jump, text: "Fern cost up 21% this week".into(), detail_text: None },
                AttentionItem { id: "a3".into(), item_kind: AttentionKind::Budget, text: "Internal has used 5% of its share".into(), detail_text: None },
            ],
            usage_stats: Some(UsageStats { task_count: Some(186), run_count: Some(1284), token_count: Some(48_200_000) }),
        }
    }
}

#[test]
fn chart_labels_sit_on_days_one_eight_fifteen_twenty_three_and_the_last_day() {
    assert_eq!(axis_days(30), vec![1, 8, 15, 23, 30]);
    assert_eq!(day_x_percent(1, 30), 0.0);
    assert!((day_x_percent(30, 30) - 100.0).abs() < 1e-9);
}

#[test]
fn chart_has_no_y_axis_labels_and_the_budget_is_text_not_a_progress_bar() {
    let html = render(attention_rest_app);
    assert!(!html.contains("role=\"progressbar\""));
    assert!(!html.contains("kit-aso__ylabel"));
    assert!(html.contains("of $500.00"));
    assert!(html.contains("54% of budget"));
    assert_eq!(html.matches("class=\"kit-aso__xlabel\"").count(), 5);
}

#[test]
fn budget_scale_tops_the_chart_at_the_budget() {
    assert_eq!(chart_top(&DAILY, 30, Some(500.0)), 500.0);
}

#[test]
fn hero_card_holds_total_pace_chart_and_stats_in_that_order() {
    let html = render(attention_rest_app);
    let hero = html.find("class=\"kit-aso__hero\"").expect("hero");
    let total = html.find("class=\"kit-aso__total\"").expect("total");
    let pace = html.find("class=\"kit-aso__pace\"").expect("pace");
    let chart = html.find("class=\"kit-aso__chart\"").expect("chart");
    let stats = html.find("class=\"kit-aso__stats\"").expect("stats");
    assert!(hero < total && total < pace && pace < chart && chart < stats);
    assert!(html.contains("On pace for"));
}

#[test]
fn all_four_project_rows_are_listed_with_projects_selected_on_the_ranked_heading() {
    let html = render(attention_rest_app);
    assert_eq!(html.matches("class=\"kit-aso__row\"").count(), 4);
    let switch = html.find("class=\"kit-aso__switch\"").expect("switch");
    let projects_pressed = html.find("aria-pressed=\"true\"").expect("pressed");
    assert!(switch < projects_pressed);
    assert!(html[projects_pressed..].starts_with("aria-pressed=\"true\""));
    assert!(html.contains("Projects"));
}

#[test]
fn worth_a_look_lists_all_three_items_with_their_open_buttons() {
    let html = render(attention_rest_app);
    assert!(html.contains("Worth a look"));
    assert_eq!(html.matches("class=\"kit-aso__item\"").count(), 3);
    assert_eq!(html.matches("class=\"kit-aso__open\"").count(), 3);
    let css = include_str!("../../assets/agent-spend-overview.css");
    assert!(css.contains("grid-auto-rows: 30%;"));
}

#[test]
fn right_panel_at_rest_shows_name_amount_change_nineteen_bars_and_four_tasks() {
    let html = render(attention_rest_app);
    assert!(html.contains("class=\"kit-aso__panel\""));
    assert!(html.contains("$118.40 · 44% of the month"));
    assert!(html.contains("up 12% vs last month"));
    assert_eq!(html.matches("class=\"kit-aso__bar-day\"").count(), 19);
    let tasks = html.find("class=\"kit-aso__tasks\"").expect("tasks");
    assert_eq!(html[tasks..].matches("<li").count(), 4);
}
