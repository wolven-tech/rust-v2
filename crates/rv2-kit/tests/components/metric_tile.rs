use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::metric_tile::{
    ChangeTone, MetricTile, MetricTileGroup, MetricValue, change_tone, change_words,
};
use rv2_kit::components::spend_flow_diagram::change_badge;

#[test]
fn change_tone_follows_lower_is_better() {
    assert_eq!(change_tone(8.0, false).1, ChangeTone::Favourable);
    assert_eq!(change_tone(8.0, true).1, ChangeTone::Unfavourable);
    assert_eq!(change_tone(-2.0, true).1, ChangeTone::Favourable);
    assert_eq!(change_tone(0.0, false).1, ChangeTone::Neutral);
}

#[test]
fn change_words_read_out_direction_and_magnitude() {
    assert_eq!(
        change_words(16.0, "16.0%", Some("vs last week")),
        "up 16.0 percent vs last week"
    );
    assert_eq!(change_words(0.0, "0.0%", None), "no change");
}

fn tile_link_app() -> Element {
    rsx! {
        MetricTile {
            metric_label: "Revenue",
            metric_value: MetricValue::Number(1234.0),
            change_percent: 8.0,
            change_note: "vs last week",
            target_href: "/revenue",
            corner_control: rsx! { button { "Period" } },
        }
    }
}

#[test]
fn metric_tile_link_names_label_value_and_change() {
    let html = render(tile_link_app);
    assert!(html.contains("href=\"/revenue\""));
    assert!(html.contains("up 8.0 percent vs last week"));
    assert!(html.contains(">Period<"));
}

fn tile_loading_app() -> Element {
    rsx! {
        MetricTile { metric_label: "Signups", metric_value: MetricValue::Text("n/a".into()), is_loading: true }
    }
}

#[test]
fn metric_tile_loading_is_busy_and_hides_the_value() {
    let html = render(tile_loading_app);
    assert!(html.contains("aria-busy=\"true\""));
    assert!(!html.contains("class=\"kit-tile__figure\""));
    assert!(!html.contains("kit-tile__figure--text"));
    assert!(!html.contains("n/a"));
}

fn tile_text_app() -> Element {
    rsx! {
        MetricTile { metric_label: "Status", metric_value: MetricValue::Text("1,000.00".into()) }
    }
}

#[test]
fn metric_tile_shows_text_values_exactly() {
    assert!(render(tile_text_app).contains("1,000.00"));
}

#[test]
fn the_badge_is_favourable_when_the_run_is_cheaper_than_the_last() {
    let (tone, text) = change_badge(17_600.0, Some(19_000.0)).expect("badge");
    assert_eq!(tone, ChangeTone::Favourable);
    assert_eq!(text, "-7.4% vs last run");
    let (tone, _) = change_badge(20_000.0, Some(19_000.0)).expect("badge");
    assert_eq!(tone, ChangeTone::Unfavourable);
}

fn chart() -> Element {
    rsx! { svg { "aria-hidden": "true" } }
}

fn populated_group() -> Element {
    rsx! {
        MetricTileGroup {
            group_label: "Summary",
            header_control: Some(rsx! {
                div { class: "kit-tile__segments", role: "group", "aria-label": "Period",
                    button { r#type: "button", class: "kit-tile__segment", "aria-pressed": "true", "7 days" }
                    button { r#type: "button", class: "kit-tile__segment", "aria-pressed": "false", "30 days" }
                }
            }),
            MetricTile {
                metric_label: "Open tasks",
                metric_value: MetricValue::Number(42.0),
                change_percent: Some(12.5),
                change_note: Some("against the prior seven days".to_string()),
                inline_chart: Some(chart()),
                footer_content: Some(rsx! { "Read 23 Nov 2026" }),
            }
            MetricTile {
                metric_label: "Median latency",
                metric_value: MetricValue::Text("1.2 s".to_string()),
                change_percent: Some(-4.0),
                change_note: Some("against the prior seven days".to_string()),
                lower_is_better: true,
                inline_chart: Some(chart()),
                footer_content: Some(rsx! { "Read 23 Nov 2026" }),
            }
            MetricTile {
                metric_label: "Cost",
                metric_value: MetricValue::Text("$18.40".to_string()),
                change_percent: Some(7.8),
                change_note: Some("against the prior seven days".to_string()),
                lower_is_better: true,
                inline_chart: Some(chart()),
                footer_content: Some(rsx! { "Read 23 Nov 2026" }),
            }
            MetricTile {
                metric_label: "Failed runs",
                metric_value: MetricValue::Number(3.0),
                change_percent: Some(-25.0),
                change_note: Some("against the prior seven days".to_string()),
                lower_is_better: true,
                inline_chart: Some(chart()),
                footer_content: Some(rsx! { "Read 23 Nov 2026" }),
            }
        }
    }
}

fn populated_with_loading_app() -> Element {
    rsx! {
        {populated_group()}
        MetricTileGroup { group_label: "Loading example",
            MetricTile {
                metric_label: "Cost",
                metric_value: MetricValue::Number(0.0),
                is_loading: true,
                inline_chart: Some(chart()),
            }
        }
    }
}

fn linked_first_tile_app() -> Element {
    rsx! {
        MetricTile {
            metric_label: "Open tasks",
            metric_value: MetricValue::Number(42.0),
            target_href: Some("/tasks".to_string()),
            corner_control: Some(rsx! {
                div { class: "kit-tile__segments", role: "group", "aria-label": "Period",
                    button { r#type: "button", class: "kit-tile__segment", "aria-pressed": "true", "7 days" }
                }
            }),
        }
    }
}

#[test]
fn populated_group_holds_four_tiles_in_one_grid() {
    let html = render(populated_group);
    assert_eq!(html.matches("class=\"kit-tile-group__grid\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-tile\"").count(), 4);
}

#[test]
fn tile_stacks_top_value_change_chart_then_footer() {
    let html = render(populated_group);
    let top = html.find("kit-tile__top").expect("top row");
    let body = html.find("kit-tile__body").expect("value line");
    let change = html.find("kit-tile__change").expect("change row");
    let chart = html.find("kit-tile__chart").expect("chart");
    let footer = html.find("kit-tile__footer").expect("footer row");
    assert!(top < body && body < change && change < chart && chart < footer);
}

#[test]
fn period_control_sits_in_the_group_header_outside_every_tile() {
    let html = render(populated_group);
    let head = html.find("kit-tile-group__head").expect("group header");
    let segments = html.find("kit-tile__segments").expect("period control");
    let grid = html.find("kit-tile-group__grid").expect("grid");
    assert!(head < segments && segments < grid);
    assert_eq!(html.matches("kit-tile__corner").count(), 0);
    assert_eq!(html.matches("aria-pressed=\"true\"").count(), 1);
}

#[test]
fn populated_charts_sit_beneath_the_change_row_never_beside_the_value() {
    let html = render(populated_group);
    assert_eq!(html.matches("data-position=\"stacked\"").count(), 4);
    assert_eq!(html.matches("data-position=\"inline\"").count(), 0);
}

#[test]
fn kpi_change_badges_follow_direction_and_favourability() {
    let html = render(populated_group);
    assert!(html.contains("↑ 12.5%"));
    assert!(html.contains("↓ 4.0%"));
    assert!(html.contains("↑ 7.8%"));
    assert!(html.contains("↓ 25.0%"));
    assert_eq!(html.matches("data-tone=\"favourable\"").count(), 3);
    assert_eq!(html.matches("data-tone=\"unfavourable\"").count(), 1);
}

#[test]
fn populated_grid_at_rest_has_no_loading_or_busy_tile() {
    let html = render(populated_group);
    assert!(!html.contains("data-loading"));
    assert!(!html.contains("aria-busy"));
    assert_eq!(html.matches("Read 23 Nov 2026").count(), 4);
}

#[test]
fn loading_example_sits_in_its_own_group_below_the_populated_grid() {
    let html = render(populated_with_loading_app);
    let grid = html.find("kit-tile-group__grid").expect("populated grid");
    let label = html.find("Loading example").expect("loading label");
    let busy = html.find("aria-busy").expect("busy loading tile");
    assert!(grid < label && label < busy);
    assert!(!html[..label].contains("data-loading"));
}

#[test]
fn linked_tile_keeps_its_corner_control_outside_the_link() {
    let html = render(linked_first_tile_app);
    let start = html.find("<a ").expect("link rendered");
    let end = start + html[start..].find("</a>").expect("link closes");
    assert!(!html[start..end].contains("kit-tile__segments"));
    assert!(html.contains("kit-tile__segments"));
}
