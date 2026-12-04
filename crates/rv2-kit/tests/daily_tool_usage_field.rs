//! Daily tool usage field: the spec's acceptance checks as SSR renders and pure logic.

use std::collections::BTreeMap;

use dioxus::prelude::*;
use rv2_kit::components::daily_tool_usage_field::{
    CellMove, DailyToolUsageField, DayUsage, ToolUsage, cell_key, describe, grouped, is_faded,
    is_safe_colour, label_indices, mix_percent, resolve_move, short_total, strength, today_total,
    tool_colours, tool_max, tooltip_align, used_keys, window_total,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn count(html: &str, needle: &str) -> usize {
    html.matches(needle).count()
}

fn tool(id: &str, name: &str, color: Option<&str>) -> ToolUsage {
    ToolUsage {
        id: id.into(),
        name: name.into(),
        color: color.map(str::to_string),
    }
}

fn day(label: &str, counts: &[(&str, u64)]) -> DayUsage {
    DayUsage {
        label: label.into(),
        counts: counts
            .iter()
            .map(|(id, n)| (id.to_string(), *n))
            .collect::<BTreeMap<_, _>>(),
    }
}

/// Two tools, three days; the last day is today.
fn small_tools() -> Vec<ToolUsage> {
    vec![
        tool("run", "Code runner", None),
        tool("docs", "Doc search", None),
    ]
}

fn small_days() -> Vec<DayUsage> {
    vec![
        day("21", &[("run", 4), ("docs", 1)]),
        day("22", &[("run", 0), ("docs", 3)]),
        day("23", &[("run", 47), ("docs", 2)]),
    ]
}

fn demo_app() -> Element {
    rsx! {
        DailyToolUsageField {
            tools: small_tools(),
            days: small_days(),
            title: "Tool Usage",
        }
    }
}

fn empty_app() -> Element {
    rsx! {
        DailyToolUsageField {
            tools: Vec::<ToolUsage>::new(),
            days: Vec::<DayUsage>::new(),
        }
    }
}

fn action_app() -> Element {
    rsx! {
        DailyToolUsageField {
            tools: small_tools(),
            days: small_days(),
            on_action: EventHandler::new(|_: ()| {}),
        }
    }
}

fn coloured_app() -> Element {
    rsx! {
        DailyToolUsageField {
            tools: vec![tool("run", "Code runner", Some("#0f766e")), tool("docs", "Doc search", None)],
            days: small_days(),
        }
    }
}

#[test]
fn field_renders_six_dots_across_three_columns_for_two_tools_and_three_days() {
    let html = render(demo_app);
    assert_eq!(count(&html, "role=\"gridcell\""), 6);
    assert_eq!(count(&html, "role=\"row\""), 2);
    assert_eq!(count(&html, "class=\"kit-tuf__days\""), 1);
    assert_eq!(count(&html, "--tuf-cols: 3"), 2);
}

#[test]
fn field_is_one_tab_stop_on_the_resting_dot() {
    let html = render(demo_app);
    assert_eq!(count(&html, "tabindex=\"0\""), 1);
    assert_eq!(count(&html, "tabindex=\"-1\""), 5);
}

#[test]
fn resting_card_shows_no_tooltip_and_the_summary_totals() {
    let html = render(demo_app);
    assert!(!html.contains("role=\"tooltip\""));
    assert!(html.contains("kit-tuf__today-count\">49<"));
    assert!(html.contains("3 days · 2 tools"));
}

#[test]
fn dot_description_names_the_tool_day_and_count() {
    let html = render(demo_app);
    assert!(html.contains("Code runner, day 23, 47 calls"));
    assert_eq!(
        describe("Code runner", "23", 47, "calls"),
        "Code runner, day 23, 47 calls"
    );
}

#[test]
fn zero_count_cells_render_in_the_unused_level_and_are_not_hidden() {
    let html = render(demo_app);
    assert_eq!(count(&html, "data-used=\"false\""), 1);
    assert_eq!(count(&html, "data-used=\"true\""), 5);
}

#[test]
fn empty_data_renders_frame_and_plain_line_with_zero_totals() {
    let html = render(empty_app);
    assert!(html.contains("No tool activity to show."));
    assert!(!html.contains("role=\"grid\""));
    assert!(html.contains("data-empty=\"true\""));
    assert_eq!(today_total(&[], &[]), 0);
    assert_eq!(window_total(&[], &[]), 0);
}

#[test]
fn action_button_renders_only_when_a_callback_is_given() {
    assert!(!render(demo_app).contains("kit-tuf__action"));
    let with = render(action_app);
    assert!(with.contains("kit-tuf__action"));
    assert!(with.contains(">Open<"));
}

#[test]
fn tool_with_explicit_colour_keeps_it_and_others_take_palette_in_order() {
    let html = render(coloured_app);
    assert!(html.contains("--tuf-tool: #0f766e"));
    assert!(html.contains("--tuf-tool: var(--kit-id-1)"));
}

#[test]
fn today_total_is_the_last_day_across_tools_and_window_is_everything() {
    let tools = small_tools();
    let days = small_days();
    assert_eq!(today_total(&tools, &days), 49);
    assert_eq!(window_total(&tools, &days), 4 + 1 + 3 + 47 + 2);
}

#[test]
fn small_counts_still_vary_because_strength_is_scaled_per_tool() {
    let days = vec![
        day("1", &[("t", 1)]),
        day("2", &[("t", 3)]),
        day("3", &[("t", 0)]),
    ];
    let max = tool_max(&days, "t");
    assert_eq!(max, 3);
    assert_eq!(strength(1, max), 1.0 / 3.0);
    assert_eq!(strength(3, max), 1.0);
    assert_eq!(strength(0, max), 0.0);
    assert_ne!(mix_percent(strength(1, max)), mix_percent(strength(3, max)));
}

#[test]
fn single_day_tool_shows_full_strength() {
    let days = vec![day("only", &[("t", 9)])];
    assert_eq!(strength(9, tool_max(&days, "t")), 1.0);
    assert_eq!(mix_percent(1.0), 100);
}

#[test]
fn palette_wraps_after_eight_tools_without_colour() {
    let tools: Vec<ToolUsage> = (0..9).map(|i| tool(&format!("t{i}"), "T", None)).collect();
    let colours = tool_colours(&tools);
    assert_eq!(colours[0], "var(--kit-id-1)");
    assert_eq!(colours[7], "var(--kit-series-2)");
    assert_eq!(colours[8], "var(--kit-id-1)");
}

#[test]
fn explicit_colour_is_kept_and_unsafe_colour_falls_back_to_palette() {
    let tools = vec![
        tool("a", "A", Some("oklch(56% 0.14 290)")),
        tool("b", "B", Some("red; background: url(x)")),
        tool("c", "C", None),
    ];
    let colours = tool_colours(&tools);
    assert_eq!(colours[0], "oklch(56% 0.14 290)");
    assert_eq!(colours[1], "var(--kit-id-1)");
    assert_eq!(colours[2], "var(--kit-id-2)");
    assert!(!is_safe_colour("red; background: url(x)"));
}

#[test]
fn compact_totals_keep_full_digits_below_threshold_then_abbreviate() {
    assert_eq!(short_total(1_284), "1,284");
    assert_eq!(short_total(99_999), "99,999");
    assert_eq!(short_total(482_400), "482k");
    assert_eq!(short_total(1_250_000), "1.2M");
    assert_eq!(short_total(2_000_000), "2M");
    assert_eq!(grouped(1_000_000), "1,000,000");
}

#[test]
fn day_labels_thin_out_but_keep_first_and_last() {
    let picked = label_indices(30, 4);
    assert!(picked.len() <= 4);
    assert_eq!(picked.first(), Some(&0));
    assert_eq!(picked.last(), Some(&29));
    assert_eq!(label_indices(3, 8), vec![0, 1, 2]);
    assert!(label_indices(0, 4).is_empty());
}

#[test]
fn arrows_and_home_end_move_within_the_row_or_column() {
    assert_eq!(resolve_move((0, 0), CellMove::Right, 2, 3), (0, 1));
    assert_eq!(resolve_move((0, 0), CellMove::Down, 2, 3), (1, 0));
    assert_eq!(resolve_move((1, 2), CellMove::Right, 2, 3), (1, 2));
    assert_eq!(resolve_move((1, 2), CellMove::Home, 2, 3), (1, 0));
    assert_eq!(resolve_move((0, 1), CellMove::End, 2, 3), (0, 2));
    assert_eq!(resolve_move((1, 1), CellMove::Up, 2, 3), (0, 1));
    assert_eq!(resolve_move((0, 1), CellMove::Left, 2, 3), (0, 0));
}

#[test]
fn picked_dot_fades_everything_not_on_its_day_or_tool() {
    let picked = Some((0, 2));
    assert!(!is_faded(picked, (0, 0)));
    assert!(!is_faded(picked, (1, 2)));
    assert!(is_faded(picked, (1, 0)));
    assert!(!is_faded(None, (1, 0)));
}

#[test]
fn used_keys_list_only_dots_with_calls() {
    let keys = used_keys(&small_tools(), &small_days());
    assert_eq!(keys.len(), 5);
    assert!(keys.contains(&cell_key("docs", "22")));
    assert!(!keys.contains(&cell_key("run", "22")));
}

#[test]
fn tooltip_aligns_to_the_edges_of_the_field() {
    assert_eq!(tooltip_align(0, 3), "start");
    assert_eq!(tooltip_align(2, 3), "end");
    assert_eq!(tooltip_align(1, 3), "center");
}
