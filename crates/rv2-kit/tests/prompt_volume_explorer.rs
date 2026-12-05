//! SSR checks for the prompt volume explorer at rest, loading, empty and with a result table, plus the pure logic
//! behind its states. The interactive paths (Down and Enter in the field, Bulk analysis, the trending switch) are
//! checked in a browser; see the module's "Browser checks" list.

use dioxus::prelude::*;
use rv2_kit::screens::prompt_volume_explorer::{
    AnalyseMode, AnalysisResult, KeywordCard, MAX_SUGGESTIONS, Movement, PromptVolumeExplorer,
    ResultsTable, SuggestGroup, SuggestionList, VolumeRow, analyse_mode, analysis_texts,
    change_text, change_words, compact_volume, first_line, move_highlight, movement,
    sample_results, share_percent, suggestions, trend_movement, trend_points,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

const TWELVE: [f64; 12] = [
    40_000.0, 41_000.0, 42_500.0, 41_800.0, 43_000.0, 44_200.0, 45_000.0, 46_100.0, 45_900.0,
    47_000.0, 48_300.0, 49_000.0,
];

fn row(id: &str, text: &str, volume: f64, change: f64) -> VolumeRow {
    VolumeRow {
        id: id.into(),
        text: text.into(),
        volume,
        change,
        trend: TWELVE.to_vec(),
    }
}

fn prompts() -> Vec<VolumeRow> {
    vec![
        row("p1", "best running shoes for flat feet", 49_400.0, 3.2),
        row("p2", "how to choose a trail running shoe", 22_100.0, -1.4),
        row("p3", "brightline vs competitor sneakers", 8_300.0, 0.0),
        row("p4", "ai answer engine optimisation basics", 14_900.0, 6.8),
        row("p5", "sustainable footwear brands", 31_000.0, -0.6),
    ]
}

fn popular() -> Vec<VolumeRow> {
    [
        ("brightline", 549_400.0, 2.1),
        ("brightline vs competitor", 12_000.0, 0.4),
        ("brightline ai visibility", 4_100.0, 5.5),
        ("gear buying guide", 88_000.0, -2.0),
        ("answer engine optimisation", 61_000.0, 9.3),
        ("content strategy", 27_500.0, 1.0),
        ("product comparison", 19_800.0, -0.2),
    ]
    .iter()
    .enumerate()
    .map(|(i, (text, volume, change))| row(&format!("pop{i}"), text, *volume, *change))
    .collect()
}

fn rising() -> Vec<VolumeRow> {
    [
        ("generative ai tools", 1_200_000.0, 14.0),
        ("answer engine optimisation", 61_000.0, 9.3),
        ("generative ai", 2_400_000.0, 7.1),
        ("brand visibility", 9_800.0, 4.2),
        ("search overviews", 3_300.0, 3.9),
        ("ai content review", 1_600.0, 2.5),
        ("content seo", 14_000.0, 1.8),
    ]
    .iter()
    .enumerate()
    .map(|(i, (text, volume, change))| row(&format!("ris{i}"), text, *volume, *change))
    .collect()
}

fn falling() -> Vec<VolumeRow> {
    [
        ("legacy seo audit", 900.0, -6.0),
        ("keyword stuffing", 1_100.0, -4.2),
    ]
    .iter()
    .enumerate()
    .map(|(i, (text, volume, change))| row(&format!("fal{i}"), text, *volume, *change))
    .collect()
}

fn at_rest() -> Element {
    rsx! {
        PromptVolumeExplorer {
            prompts: prompts(),
            popular: popular(),
            rising: rising(),
            falling: falling(),
        }
    }
}

fn loading() -> Element {
    rsx! {
        PromptVolumeExplorer {
            prompts: prompts(),
            popular: popular(),
            rising: rising(),
            loading: true,
        }
    }
}

fn empty() -> Element {
    rsx! {
        PromptVolumeExplorer {
            prompts: prompts(),
            empty: true,
        }
    }
}

fn one_result_table() -> Element {
    let rows = vec![AnalysisResult {
        text: "best running shoes for flat feet".into(),
        volume: 49_400.0,
        change: 3.2,
        trend: TWELVE.to_vec(),
        share: 0.374,
    }];
    rsx! { ResultsTable { rows } }
}

fn listbox() -> Element {
    rsx! {
        SuggestionList {
            id: "list",
            items: prompts()[..2].to_vec(),
            highlight: Some(1),
            label: "Relevant searches, Prompts",
        }
    }
}

#[test]
fn rest_state_lists_seven_popular_and_seven_rising_rows_and_no_panel() {
    let html = render(at_rest);
    assert_eq!(html.matches("class=\"kit-pve__kw\"").count(), 14, "{html}");
    assert!(!html.contains("kit-pve__panel"), "{html}");
    assert!(!html.contains("role=\"listbox\""), "{html}");
}

#[test]
fn field_is_a_combobox_that_reports_collapsed_at_rest() {
    let html = render(at_rest);
    assert!(html.contains("role=\"combobox\""), "{html}");
    assert!(html.contains("aria-expanded=\"false\""), "{html}");
    assert!(!html.contains("aria-controls="), "{html}");
}

#[test]
fn loading_shows_placeholders_in_place_of_keyword_rows_and_keeps_the_field() {
    let html = render(loading);
    assert!(html.contains("kit-pve__ph"), "{html}");
    assert_eq!(html.matches("class=\"kit-pve__kw\"").count(), 0, "{html}");
    assert!(html.contains("role=\"combobox\""), "{html}");
}

#[test]
fn empty_shows_one_message_per_keyword_list_in_words() {
    let html = render(empty);
    assert!(html.contains("No popular keywords yet."), "{html}");
    assert!(html.contains("No rising keywords yet."), "{html}");
    assert!(html.contains("role=\"combobox\""), "{html}");
}

#[test]
fn keyword_rows_show_compact_volumes_and_signed_changes() {
    let html = render(at_rest);
    assert!(html.contains("549.4k"), "{html}");
    assert!(html.contains("+2.1%"), "{html}");
}

#[test]
fn keyword_card_with_no_rows_and_no_loading_states_its_message() {
    fn card() -> Element {
        rsx! {
            KeywordCard {
                heading: "Falling keywords",
                rows: Vec::new(),
                empty_text: "No falling keywords yet.",
            }
        }
    }
    let html = render(card);
    assert!(html.contains("No falling keywords yet."), "{html}");
}

#[test]
fn analysis_table_has_five_column_headers_and_a_row_with_a_whole_percent_share() {
    let html = render(one_result_table);
    assert_eq!(html.matches("<th scope=\"col\"").count(), 5, "{html}");
    assert_eq!(html.matches("<tr").count(), 2, "{html}");
    assert!(html.contains("37%"), "{html}");
    assert!(html.contains("49.4k"), "{html}");
    assert_eq!(html.matches("kit-pve__col-share").count(), 2, "{html}");
}

#[test]
fn relevant_searches_mark_one_option_selected_and_name_the_listbox() {
    let html = render(listbox);
    assert!(html.contains("role=\"listbox\""), "{html}");
    assert_eq!(html.matches("aria-selected=\"true\"").count(), 1, "{html}");
    assert!(html.contains("id=\"list-1\""), "{html}");
}

#[test]
fn compact_volume_uses_k_m_and_b_and_never_shows_1000k() {
    assert_eq!(compact_volume(412.0), "412");
    assert_eq!(compact_volume(1_200.0), "1.2k");
    assert_eq!(compact_volume(549_400.0), "549.4k");
    assert_eq!(compact_volume(1_000.0), "1k");
    assert_eq!(compact_volume(999_950.0), "1M");
    assert_eq!(compact_volume(1_200_000.0), "1.2M");
    assert_eq!(compact_volume(1_200_000_000.0), "1.2B");
}

#[test]
fn change_shows_a_sign_and_flat_changes_read_no_change() {
    assert_eq!(change_text(3.24), "+3.2%");
    assert_eq!(change_text(-1.44), "-1.4%");
    assert_eq!(change_text(0.04), "No change");
    assert_eq!(movement(0.04), Movement::Flat);
    assert_eq!(movement(-2.0), Movement::Down);
    assert_eq!(change_words(-1.44), "down 1.4 percent");
}

#[test]
fn share_is_a_whole_percentage_clamped_to_the_box() {
    assert_eq!(share_percent(0.374), 37);
    assert_eq!(share_percent(1.7), 100);
    assert_eq!(share_percent(-0.2), 0);
    assert_eq!(share_percent(f64::NAN), 0);
}

#[test]
fn trend_direction_compares_the_first_and_last_month() {
    assert_eq!(trend_movement(&[1.0, 2.0, 5.0]), Movement::Up);
    assert_eq!(trend_movement(&[]), Movement::Flat);
    assert_eq!(trend_points(&[], 60.0, 18.0), "");
    assert_eq!(trend_points(&[1.0, 1.0], 60.0, 18.0), "0.0,9.0 60.0,9.0");
}

#[test]
fn relevant_searches_match_case_insensitively_without_repeats_and_cap_the_list() {
    let found = suggestions(SuggestGroup::Prompts, &prompts(), &[], &[], &[], "  SHOE ");
    assert_eq!(found.len(), 2);
    assert!(suggestions(SuggestGroup::Prompts, &prompts(), &[], &[], &[], "   ").is_empty());

    let page = suggestions(
        SuggestGroup::Page,
        &[],
        &popular(),
        &rising(),
        &falling(),
        "answer engine",
    );
    assert_eq!(
        page.len(),
        1,
        "a keyword in both popular and rising is listed once"
    );

    let many: Vec<VolumeRow> = (0..20)
        .map(|i| row(&format!("m{i}"), &format!("shoe {i}"), 1_000.0, 0.0))
        .collect();
    let capped = suggestions(SuggestGroup::Prompts, &many, &[], &[], &[], "shoe");
    assert_eq!(capped.len(), MAX_SUGGESTIONS);
}

#[test]
fn highlight_starts_on_the_first_or_last_item_and_stops_at_the_ends() {
    assert_eq!(move_highlight(None, 3, 1), Some(0));
    assert_eq!(move_highlight(None, 3, -1), Some(2));
    assert_eq!(move_highlight(Some(2), 3, 1), Some(2));
    assert_eq!(move_highlight(Some(0), 3, -1), Some(0));
    assert_eq!(move_highlight(Some(0), 0, 1), None);
}

#[test]
fn bulk_analysis_splits_three_lines_into_three_texts_and_drops_blank_ones() {
    let texts = analysis_texts("best shoes\n\n  trail shoes  \nsneakers\n", true);
    assert_eq!(texts, vec!["best shoes", "trail shoes", "sneakers"]);
    assert_eq!(analysis_texts("  best shoes  ", false), vec!["best shoes"]);
    assert!(analysis_texts("   ", false).is_empty());
}

#[test]
fn turning_bulk_off_keeps_the_first_line() {
    assert_eq!(first_line("one\ntwo\nthree"), "one");
    assert_eq!(first_line(""), "");
}

#[test]
fn a_url_mode_needs_every_text_to_read_as_an_address() {
    let urls = vec![
        "brightline.com".to_string(),
        "https://example.org/a".to_string(),
    ];
    assert_eq!(analyse_mode(&urls), AnalyseMode::Url);
    let mixed = vec!["brightline.com".to_string(), "best shoes".to_string()];
    assert_eq!(analyse_mode(&mixed), AnalyseMode::Keyword);
    assert_eq!(analyse_mode(&[]), AnalyseMode::Keyword);
}

#[test]
fn sample_numbers_are_steady_for_the_same_text_and_stay_in_range() {
    let texts = vec!["best shoes".to_string(), "trail shoes".to_string()];
    let first = sample_results(&texts, AnalyseMode::Keyword);
    let second = sample_results(&texts, AnalyseMode::Keyword);
    assert_eq!(first, second);
    assert_eq!(first.len(), 2);
    for result in &first {
        assert_eq!(result.trend.len(), 12);
        assert!((0.0..=1.0).contains(&result.share));
    }
}
