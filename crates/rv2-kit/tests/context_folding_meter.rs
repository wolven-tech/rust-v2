//! Context folding meter: pure logic and SSR renders of the main states.

use dioxus::prelude::*;
use rv2_kit::components::context_folding_meter::{
    ContextFoldingMeter, ContextItem, ItemKind, Source, default_token_text, display_order,
    extra_source_count, fold_message, has_card, kinds_present, mark_count, over_auto_fold,
    row_label, size_before, slice_widths, unnamed_source_count,
};
use rv2_kit::components::series_trend_chart::{share, share_label};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn count(html: &str, needle: &str) -> usize {
    html.matches(needle).count()
}

fn named(name: &str) -> Source {
    Source {
        name: name.into(),
        mark: None,
        glyph: None,
    }
}

/// Nine entries summing to 76,500 tokens: 38 percent of a 200K window.
fn fixture() -> Vec<ContextItem> {
    let mut tools = ContextItem::new("tools", ItemKind::Tools, "Tool definitions", 9_800.0);
    tools.sources = vec![
        named("Repo search"),
        named("Issue tracker"),
        named("Docs index"),
        named("Calendar"),
    ];
    tools.sources_total = Some(6);
    vec![
        ContextItem::new("system", ItemKind::System, "System prompt", 3_200.0),
        tools,
        ContextItem::new(
            "user-1",
            ItemKind::User,
            "Request: fix the rounding bug",
            400.0,
        ),
        ContextItem::new("plan", ItemKind::Assistant, "Plan", 600.0),
        ContextItem::new("search", ItemKind::Tool, "Code search: round_to", 6_200.0),
        ContextItem::new("file-a", ItemKind::File, "Read src/money.rs", 18_400.0),
        ContextItem::new("file-b", ItemKind::File, "Read src/format.rs", 14_100.0),
        ContextItem::new(
            "note",
            ItemKind::Assistant,
            "Note on half-even rounding",
            1_200.0,
        ),
        ContextItem::new("file-c", ItemKind::File, "Read tests/money.rs", 22_600.0),
    ]
}

/// The fixture with a summary folding the plan, both file reads and the note.
fn folded_fixture() -> Vec<ContextItem> {
    let mut items = fixture();
    let mut summary = ContextItem::new("summary-1", ItemKind::Summary, "Earlier reads", 2_400.0);
    summary.folds = vec![
        "plan".into(),
        "file-a".into(),
        "file-b".into(),
        "note".into(),
    ];
    summary.tokens_before = Some(34_300.0);
    items.push(summary);
    items
}

fn at_rest() -> Element {
    rsx! {
        ContextFoldingMeter {
            items: fixture(),
            window_size: 200_000.0,
            model_tag: "Model A",
            title: "Fix the rounding bug",
            on_compact: move |_| {},
        }
    }
}

fn over_fold_point() -> Element {
    rsx! {
        ContextFoldingMeter { items: fixture(), window_size: 90_000.0, on_compact: move |_| {} }
    }
}

fn compacting() -> Element {
    rsx! {
        ContextFoldingMeter {
            items: fixture(),
            window_size: 200_000.0,
            compacting_ids: vec!["file-a".to_string(), "note".to_string()],
            on_compact: move |_| {},
        }
    }
}

fn after_fold() -> Element {
    rsx! {
        ContextFoldingMeter { items: folded_fixture(), window_size: 200_000.0, on_compact: move |_| {} }
    }
}

fn without_action() -> Element {
    rsx! {
        ContextFoldingMeter { items: fixture(), window_size: 200_000.0 }
    }
}

fn empty_window() -> Element {
    rsx! {
        ContextFoldingMeter { items: Vec::new(), window_size: 200_000.0, on_compact: move |_| {} }
    }
}

#[test]
fn token_figures_use_one_decimal_and_drop_a_zero_fraction() {
    assert_eq!(default_token_text(76_500.0), "76.5K");
    assert_eq!(default_token_text(200_000.0), "200K");
    assert_eq!(default_token_text(9_800.0), "9.8K");
    assert_eq!(default_token_text(400.0), "400");
    assert_eq!(default_token_text(0.0), "0");
}

#[test]
fn fixture_reads_38_percent_of_the_window() {
    assert_eq!(share_label(share(76_500.0, 200_000.0)), "38%");
}

#[test]
fn auto_fold_point_is_80_percent_and_at_it_the_warning_applies() {
    assert_eq!(default_token_text(200_000.0 * 0.8), "160K");
    assert!(over_auto_fold(0.8, 0.8));
    assert!(!over_auto_fold(0.79, 0.8));
}

#[test]
fn summary_takes_the_place_of_its_first_folded_entry_and_the_folded_leave() {
    let items = folded_fixture();
    let order = display_order(&items);
    let ids: Vec<&str> = order.iter().map(|&i| items[i].id.as_str()).collect();
    assert_eq!(
        ids,
        ["system", "tools", "user-1", "summary-1", "search", "file-c"]
    );
}

#[test]
fn summary_without_present_entries_stays_at_its_own_position() {
    let mut summary = ContextItem::new("s", ItemKind::Summary, "Gone", 100.0);
    summary.folds = vec!["missing".into()];
    let items = vec![
        ContextItem::new("a", ItemKind::User, "A", 10.0),
        summary,
        ContextItem::new("b", ItemKind::User, "B", 10.0),
    ];
    assert_eq!(display_order(&items), vec![0, 1, 2]);
}

#[test]
fn fold_message_matches_the_announcement_in_the_spec() {
    let items = folded_fixture();
    let summary = &items[items.len() - 1];
    assert_eq!(size_before(summary, &items), 34_300.0);
    assert_eq!(
        fold_message(summary, &items, default_token_text),
        "Folded 4 entries, from 34.3K to 2.4K tokens"
    );
}

#[test]
fn sources_draw_three_marks_and_count_the_rest_of_the_total() {
    let items = fixture();
    let tools = &items[1];
    assert_eq!(mark_count(tools), 3);
    assert_eq!(extra_source_count(tools), 3);
    assert_eq!(unnamed_source_count(tools), 2);
    assert!(has_card(tools));
    assert!(!has_card(&items[0]));
}

#[test]
fn slices_are_clipped_in_order_so_the_bar_never_passes_the_window() {
    let widths = slice_widths(&[60.0, 60.0, 10.0], 100.0);
    assert_eq!(widths, vec![60.0, 40.0, 0.0]);
}

#[test]
fn legend_lists_each_kind_present_once_in_the_fixed_order() {
    assert_eq!(
        kinds_present(&fixture()),
        [
            ItemKind::System,
            ItemKind::Tools,
            ItemKind::User,
            ItemKind::Assistant,
            ItemKind::Tool,
            ItemKind::File,
        ]
    );
}

#[test]
fn row_names_carry_kind_label_and_tokens_and_a_summary_what_it_replaced() {
    let items = folded_fixture();
    let summary = &items[items.len() - 1];
    assert_eq!(
        row_label(&items[0], "3.2K", None),
        "System: System prompt, 3.2K tokens"
    );
    assert_eq!(
        row_label(summary, "2.4K", Some("34.3K")),
        "Summary: Earlier reads, 2.4K tokens, replaces 4 entries, was 34.3K tokens"
    );
}

#[test]
fn at_rest_shows_the_figures_the_percentage_and_the_auto_fold_point() {
    let html = render(at_rest);
    assert!(html.contains("76.5K of 200K"));
    assert!(html.contains("aria-valuetext=\"76.5K of 200K tokens\""));
    assert!(html.contains("38%"));
    assert!(html.contains("Auto-compacts at 160K"));
    assert!(html.contains("left:80.000%"));
    assert_eq!(count(&html, "class=\"kit-cfm__item\""), 9);
    assert_eq!(count(&html, "data-level=\"warn\""), 0);
    assert_eq!(count(&html, "class=\"kit-cfm__legend-item\""), 6);
}

#[test]
fn the_list_is_one_tab_stop_with_the_first_row_active() {
    let html = render(at_rest);
    assert_eq!(count(&html, "tabindex=\"0\""), 1);
    assert_eq!(count(&html, "tabindex=\"-1\""), 8);
}

#[test]
fn tools_row_shows_three_marks_and_the_unnamed_count() {
    let html = render(at_rest);
    assert_eq!(count(&html, "class=\"kit-cfm__face\""), 3);
    assert!(html.contains("+3"));
}

#[test]
fn over_the_fold_point_the_percentage_and_figures_say_compaction_is_automatic() {
    let html = render(over_fold_point);
    assert!(html.contains("85%"));
    assert!(html.contains("Compacts automatically at 72K"));
    assert!(count(&html, "data-level=\"warn\"") >= 2);
}

#[test]
fn compacting_marks_rows_and_slices_and_the_header_reads_the_count() {
    let html = render(compacting);
    assert!(html.contains("Compacting 2"));
    assert_eq!(count(&html, "class=\"kit-cfm__tag\""), 2);
    assert_eq!(count(&html, "data-compacting=\"true\""), 4);
}

#[test]
fn a_summary_row_replaces_its_entries_and_strikes_through_the_earlier_size() {
    let html = render(after_fold);
    assert!(html.contains("4 folded"));
    assert!(html.contains("34.3K"));
    assert!(html.contains("2.4K"));
    assert_eq!(count(&html, "class=\"kit-cfm__item\""), 6);
    assert_eq!(count(&html, "class=\"kit-cfm__before\""), 1);
    assert!(count(&html, "data-kind=\"summary\"") >= 2);
}

#[test]
fn compact_action_appears_only_when_a_handler_is_given() {
    assert!(render(at_rest).contains("Compact now"));
    assert!(!render(without_action).contains("Compact now"));
}

#[test]
fn empty_window_shows_zero_figures_and_no_rows() {
    let html = render(empty_window);
    assert!(html.contains("0 of 200K"));
    assert!(html.contains("0%"));
    assert_eq!(count(&html, "class=\"kit-cfm__item\""), 0);
    assert_eq!(count(&html, "class=\"kit-cfm__legend-item\""), 0);
    assert!(html.contains("Compact now"));
}
