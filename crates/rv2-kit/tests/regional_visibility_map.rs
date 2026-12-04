//! Regional visibility map: SSR renders of each state, and the pure logic behind the map and list.

use dioxus::prelude::*;
use rv2_affect::date_picker::Day;
use rv2_kit::screens::regional_visibility_map::{
    FigureLine, InsightTab, ListStep, MapZoom, Measure, Period, Region, RegionChange,
    RegionalVisibilityMap, change_sign, change_text, domain, figure_lines, movement_words,
    position_of, radio_step, ranked, row_label, step_index, tone_index, value_text, value_words,
    zoom_for_region,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn count(html: &str, needle: &str) -> usize {
    html.matches(needle).count()
}

fn region(
    region_id: &str,
    name: &str,
    visibility: f64,
    share_of_voice: f64,
    sentiment: f64,
    change: (f64, f64, f64),
) -> Region {
    Region {
        region_id: region_id.into(),
        name: name.into(),
        flag: None,
        visibility,
        share_of_voice,
        sentiment,
        change: RegionChange {
            visibility: change.0,
            share_of_voice: change.1,
            sentiment: change.2,
        },
    }
}

fn sample_rows() -> Vec<Region> {
    vec![
        region("840", "United States", 65.0, 41.2, 0.42, (4.0, 1.8, 0.05)),
        region("124", "Canada", 52.4, 33.0, 0.37, (2.1, -0.6, -0.02)),
        region("076", "Brazil", 38.9, 22.7, 0.21, (3.2, 1.1, 0.04)),
        region("484", "Mexico", 31.7, 18.5, 0.12, (-1.4, -0.9, 0.03)),
        region("392", "Japan", 17.5, 10.2, 0.14, (0.3, -0.2, 0.06)),
    ]
}

fn sample_app() -> Element {
    rsx! {
        RegionalVisibilityMap {
            region_rows: sample_rows(),
            answer_count: 4800u32,
            reading_date: Some(Day { year: 2026, month: 11, day: 30 }),
        }
    }
}

fn loading_app() -> Element {
    rsx! {
        RegionalVisibilityMap { region_rows: sample_rows(), is_loading: true }
    }
}

fn empty_app() -> Element {
    rsx! {
        RegionalVisibilityMap { is_empty: true }
    }
}

fn hooked_app() -> Element {
    rsx! {
        RegionalVisibilityMap {
            region_rows: sample_rows(),
            root_hook: Some("harbor-regions".to_string()),
        }
    }
}

#[test]
fn sample_state_shows_regions_tab_selected_and_seven_tabs_split_five_and_more() {
    let html = render(sample_app);
    assert!(html.contains("data-state=\"sample\""), "{html}");
    assert_eq!(count(&html, "role=\"tab\""), 5, "{html}");
    assert!(html.contains("aria-selected=\"true\""), "{html}");
    assert!(html.contains(">Regions<"), "{html}");
    assert!(html.contains(">More<"), "{html}");
}

#[test]
fn answer_count_button_shows_the_count_in_a_polite_live_region() {
    let html = render(sample_app);
    assert!(html.contains("kit-rmap__answers-count"), "{html}");
    assert!(html.contains("aria-live=\"polite\""), "{html}");
    assert!(html.contains(">4800<"), "{html}");
}

#[test]
fn period_control_offers_four_radio_choices_with_one_checked() {
    let html = render(sample_app);
    assert_eq!(count(&html, "role=\"radio\""), 7, "{html}");
    assert!(
        html.contains("7 days") && html.contains("15 days"),
        "{html}"
    );
    assert!(
        html.contains("30 days") && html.contains("Custom"),
        "{html}"
    );
    assert_eq!(count(&html, "aria-checked=\"true\""), 2, "{html}");
}

#[test]
fn list_has_one_option_per_region_with_a_spelled_out_name() {
    let html = render(sample_app);
    assert_eq!(count(&html, "role=\"option\""), 5, "{html}");
    assert!(
        html.contains(
            "United States: Visibility 65.0 percent, up 4.0 percent on the period before"
        ),
        "{html}"
    );
}

#[test]
fn negative_change_shows_a_minus_sign_and_an_unfavourable_word() {
    let html = render(sample_app);
    assert!(
        html.contains(
            "Mexico: Visibility 31.7 percent, down 1.4 percent, unfavourable, on the period before"
        ),
        "{html}"
    );
    assert!(html.contains("\u{2212}1.4 pts"), "{html}");
    assert!(html.contains("+4.0 pts"), "{html}");
}

#[test]
fn top_ranked_country_is_most_intensely_shaded_and_unlisted_countries_are_neutral() {
    let html = render(sample_app);
    assert!(
        html.contains("data-region=\"840\" data-tone=\"4\""),
        "{html}"
    );
    assert!(
        html.contains("data-region=\"276\" data-tone=\"none\""),
        "{html}"
    );
}

#[test]
fn map_is_one_image_named_for_its_measure_and_zoom() {
    let html = render(sample_app);
    assert!(
        html.contains("aria-label=\"Visibility by country, Whole world\""),
        "{html}"
    );
    assert!(html.contains("viewBox=\"0 0 1000 500\""), "{html}");
}

#[test]
fn no_row_is_selected_and_no_card_is_open_at_rest() {
    let html = render(sample_app);
    assert_eq!(count(&html, "data-selected=\"true\""), 0, "{html}");
    assert_eq!(count(&html, "data-open=\"true\""), 0, "{html}");
    assert_eq!(count(&html, "data-active=\"true\""), 0, "{html}");
}

#[test]
fn chart_settings_button_is_a_menu_trigger_and_menu_is_closed_at_rest() {
    let html = render(sample_app);
    assert!(html.contains("aria-label=\"Chart settings\""), "{html}");
    assert!(html.contains("aria-haspopup=\"menu\""), "{html}");
    assert_eq!(count(&html, "role=\"menu\""), 0, "{html}");
}

#[test]
fn loading_state_is_neutral_busy_and_shows_placeholder_rows_without_a_listbox() {
    let html = render(loading_app);
    assert!(html.contains("data-state=\"loading\""), "{html}");
    assert!(html.contains("aria-busy=\"true\""), "{html}");
    assert_eq!(count(&html, "kit-rmap__skeleton-row"), 5, "{html}");
    assert!(html.contains("Loading regions"), "{html}");
    assert_eq!(count(&html, "role=\"listbox\""), 0, "{html}");
    assert_eq!(count(&html, "data-tone=\"none\""), 15, "{html}");
}

#[test]
fn empty_state_keeps_the_map_neutral_and_shows_the_note_in_place_of_rows() {
    let html = render(empty_app);
    assert!(html.contains("data-state=\"empty\""), "{html}");
    assert!(
        html.contains("No answers exist for this period yet."),
        "{html}"
    );
    assert_eq!(count(&html, "role=\"listbox\""), 0, "{html}");
    assert_eq!(count(&html, "role=\"option\""), 0, "{html}");
    assert_eq!(count(&html, "data-tone=\"4\""), 0, "{html}");
}

#[test]
fn the_list_is_a_single_tab_stop_driven_by_active_descendant() {
    let html = render(sample_app);
    assert_eq!(count(&html, "role=\"listbox\""), 1, "{html}");
    assert!(html.contains("tabindex=\"0\""), "{html}");
}

#[test]
fn root_hook_is_placed_on_the_root_element() {
    let html = render(hooked_app);
    assert!(html.contains("data-hook=\"harbor-regions\""), "{html}");
}

#[test]
fn sort_puts_the_highest_value_first_and_breaks_ties_by_name() {
    let rows = sample_rows();
    let sorted = ranked(&rows, Measure::Visibility);
    let names: Vec<&str> = sorted.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(
        names,
        ["United States", "Canada", "Brazil", "Mexico", "Japan"]
    );

    let by_share = ranked(&rows, Measure::ShareOfVoice);
    assert_eq!(by_share[0].name, "United States");
    assert_eq!(by_share[1].name, "Canada");
}

#[test]
fn sort_breaks_equal_values_alphabetically() {
    let rows = vec![
        region("1", "Zed", 10.0, 0.0, 0.0, (0.0, 0.0, 0.0)),
        region("2", "Abe", 10.0, 0.0, 0.0, (0.0, 0.0, 0.0)),
    ];
    let sorted = ranked(&rows, Measure::Visibility);
    assert_eq!(sorted[0].name, "Abe");
}

#[test]
fn domain_starts_at_zero_for_counts_and_at_the_low_for_sentiment() {
    let rows = sample_rows();
    assert_eq!(domain(Measure::Visibility, &rows), (0.0, 65.0));
    let (low, high) = domain(Measure::Sentiment, &rows);
    assert!((low - 0.12).abs() < 1e-9, "{low}");
    assert!((high - 0.42).abs() < 1e-9, "{high}");
    assert_eq!(domain(Measure::Visibility, &[]), (0.0, 0.0));
}

#[test]
fn tone_steps_run_from_the_lowest_to_the_top_step() {
    assert_eq!(tone_index(0.0, 0.0, 65.0), 0);
    assert_eq!(tone_index(65.0, 0.0, 65.0), 4);
    assert_eq!(tone_index(32.5, 0.0, 65.0), 2);
    assert_eq!(tone_index(3.0, 3.0, 3.0), 4);
}

#[test]
fn list_steps_clamp_at_the_ends_and_start_from_nothing() {
    assert_eq!(step_index(5, Some(2), ListStep::Next), Some(3));
    assert_eq!(step_index(5, Some(4), ListStep::Next), Some(4));
    assert_eq!(step_index(5, Some(0), ListStep::Previous), Some(0));
    assert_eq!(step_index(5, Some(2), ListStep::First), Some(0));
    assert_eq!(step_index(5, Some(2), ListStep::Last), Some(4));
    assert_eq!(step_index(5, None, ListStep::Next), Some(0));
    assert_eq!(step_index(5, None, ListStep::Previous), Some(4));
    assert_eq!(step_index(0, None, ListStep::Next), None);
}

#[test]
fn radio_groups_wrap_on_arrows_and_jump_on_home_and_end() {
    assert_eq!(radio_step(3, 2, &Key::ArrowRight), Some(0));
    assert_eq!(radio_step(3, 0, &Key::ArrowLeft), Some(2));
    assert_eq!(radio_step(3, 1, &Key::Home), Some(0));
    assert_eq!(radio_step(3, 1, &Key::End), Some(2));
    assert_eq!(radio_step(3, 1, &Key::Enter), None);
}

#[test]
fn position_of_finds_an_active_row_by_id() {
    let ids = vec!["840".to_string(), "124".to_string()];
    assert_eq!(position_of(&ids, Some("124")), Some(1));
    assert_eq!(position_of(&ids, Some("276")), None);
    assert_eq!(position_of(&ids, None), None);
}

#[test]
fn zoom_presets_group_countries_into_the_three_parts_of_the_world() {
    assert_eq!(zoom_for_region("840"), MapZoom::Americas);
    assert_eq!(zoom_for_region("276"), MapZoom::Europe);
    assert_eq!(zoom_for_region("392"), MapZoom::Asia);
    assert_eq!(zoom_for_region("643"), MapZoom::World);
    assert_eq!(MapZoom::default(), MapZoom::World);
}

#[test]
fn movement_words_name_direction_and_flag_falls_as_unfavourable() {
    assert_eq!(
        movement_words(Measure::Visibility, 4.0),
        "up 4.0 percent on the period before"
    );
    assert_eq!(
        movement_words(Measure::Visibility, -1.4),
        "down 1.4 percent, unfavourable, on the period before"
    );
    assert_eq!(
        movement_words(Measure::Sentiment, 0.0),
        "unchanged on the period before"
    );
    assert_eq!(
        movement_words(Measure::Sentiment, 0.05),
        "up 0.1 points on the period before"
    );
}

#[test]
fn change_text_signs_positive_and_negative_movement() {
    assert_eq!(change_text(4.0), "+4.0 pts");
    assert_eq!(change_text(-1.4), "\u{2212}1.4 pts");
    assert_eq!(change_sign(0.0), "flat");
}

#[test]
fn values_read_as_percentages_or_a_plain_score() {
    assert_eq!(value_text(Measure::Visibility, 12.34), "12.3%");
    assert_eq!(value_text(Measure::Sentiment, 0.4), "0.40");
    assert_eq!(value_words(Measure::ShareOfVoice, 8.9), "8.9 percent");
}

#[test]
fn row_label_joins_country_measure_value_and_movement() {
    let row = region("076", "Brazil", 38.9, 22.7, 0.21, (3.2, 1.1, 0.04));
    assert_eq!(
        row_label(&row, Measure::Visibility),
        "Brazil: Visibility 38.9 percent, up 3.2 percent on the period before"
    );
}

#[test]
fn figure_lines_cover_each_measure_in_order() {
    let row = region("484", "Mexico", 31.7, 18.5, 0.12, (-1.4, -0.9, 0.03));
    let lines: Vec<FigureLine> = figure_lines(&row);
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0].label, "Visibility");
    assert_eq!(lines[0].sign, "down");
    assert_eq!(lines[2].label, "Sentiment");
    assert_eq!(lines[2].sign, "up");
}

#[test]
fn period_and_tab_defaults_match_the_spec() {
    assert_eq!(Period::default(), Period::Days30);
    assert_eq!(InsightTab::default(), InsightTab::Regions);
    assert_eq!(Measure::default(), Measure::Visibility);
}
