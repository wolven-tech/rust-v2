use crate::common::{render, rule_body};
use crate::{css_block, option};
use dioxus::prelude::*;
use rv2_kit::components::multi_select_lookup::{
    LookupOption, MultiSelectLookup, OptionImage, create_offered, highlight_parts,
    matching_indices, overflow, toggle_pick, visible_rows,
};

fn approvers() -> Vec<LookupOption> {
    let person = |value: &str, label: &str, group: &str| LookupOption {
        option_hint: Some("Role".into()),
        option_group: Some(group.into()),
        ..LookupOption::new(value, label)
    };
    vec![
        person("ada", "Ada Lovelace", "Platform"),
        person("ben", "Ben Carter", "Platform"),
        person("dana", "Dana Ruiz", "Support"),
        person("farah", "Farah Nasser", "Operations"),
    ]
}

fn open_lookup() -> String {
    render(|| {
        rsx! {
            MultiSelectLookup {
                option_list: approvers(),
                selected_values: Some(vec!["ben".to_string(), "dana".to_string()]),
                field_caption: Some("Approvers".to_string()),
                empty_hint: "Add approvers",
                start_open: true,
            }
        }
    })
}

fn closed_lookup() -> String {
    render(|| {
        rsx! {
            MultiSelectLookup {
                option_list: approvers(),
                field_caption: Some("Approvers".to_string()),
                empty_hint: "Add approvers",
            }
        }
    })
}

#[test]
fn open_trigger_carries_its_disclosure_and_the_popover_follows_the_field() {
    let html = open_lookup();
    assert!(html.contains("data-open=\"true\""));
    let field = html.find("class=\"kit-msl__field\"").expect("field");
    let disclosure = html
        .find("class=\"kit-msl__disclosure\"")
        .expect("disclosure");
    let list = html.find("class=\"kit-msl__list\"").expect("popover");
    assert!(field < disclosure && disclosure < list);
    assert_eq!(html.matches("class=\"kit-msl__disclosure\"").count(), 1);
}

#[test]
fn closed_trigger_renders_no_popover_and_the_placeholder_names_the_pick() {
    let html = closed_lookup();
    assert!(!html.contains("class=\"kit-msl__list\""));
    assert!(html.contains("placeholder=\"Add approvers\""));
}

#[test]
fn foot_bar_sits_inside_the_popover_with_count_and_both_key_hints() {
    let html = open_lookup();
    let list = html.find("class=\"kit-msl__list\"").expect("popover");
    let foot = html.find("class=\"kit-msl__foot\"").expect("foot bar");
    assert!(foot > list);
    let foot_html = &html[foot..];
    assert!(foot_html.contains("2 selected"));
    assert!(foot_html.contains("↑↓"));
    assert!(foot_html.contains("Enter"));
}

#[test]
fn lookup_styles_draw_every_edge_and_placeholder_from_a_token() {
    let css = include_str!("../../assets/multi-select-lookup.css");
    assert!(!css.contains('#'));
    assert!(!css.contains("rgb("));
    assert!(!css.contains("hsl("));
    assert!(
        rule_body(css, "\n.kit-msl__field {").contains("border: 1px solid var(--kit-msl-edge)")
    );
    assert!(rule_body(css, "\n.kit-msl__list {").contains("border: 1px solid var(--kit-msl-edge)"));
    assert!(rule_body(css, "\n.kit-msl__key {").contains("border: 1px solid var(--kit-msl-edge)"));
}

#[test]
fn dark_edge_token_is_the_stronger_rule_so_edges_leave_the_card_surface() {
    let css = include_str!("../../assets/multi-select-lookup.css");
    assert!(
        rule_body(css, ":is([data-theme=\"dark\"], .dark) .kit-msl {")
            .contains("--kit-msl-edge: var(--kit-rule)")
    );
    assert!(rule_body(css, ".kit-msl {").contains("--kit-msl-edge: var(--kit-rule-soft)"));
}

#[test]
fn dark_placeholder_uses_the_muted_ink_token_at_full_opacity() {
    let css = include_str!("../../assets/multi-select-lookup.css");
    let body = rule_body(css, "kit-msl__input::placeholder");
    assert!(body.contains("color: var(--kit-ink-muted)"));
    assert!(body.contains("opacity: 1"));
}

#[test]
fn lookup_matches_label_and_terms_case_insensitively() {
    let mut second = option("b", "Lisbon");
    second.match_terms = vec!["Portugal".to_string()];
    let options = vec![option("a", "Madrid"), second];
    assert_eq!(matching_indices(&options, "MA"), vec![0]);
    assert_eq!(matching_indices(&options, "port"), vec![1]);
    assert_eq!(
        highlight_parts("Madrid", "ad"),
        ("M".into(), "ad".into(), "rid".into())
    );
}

#[test]
fn lookup_toggles_picks_and_replaces_in_single_mode() {
    let picked = vec!["a".to_string()];
    assert_eq!(toggle_pick(&picked, "a", true), Vec::<String>::new());
    assert_eq!(
        toggle_pick(&picked, "b", true),
        vec!["a".to_string(), "b".to_string()]
    );
    assert_eq!(toggle_pick(&picked, "b", false), vec!["b".to_string()]);
}

#[test]
fn lookup_overflow_counts_hidden_chips() {
    assert_eq!(overflow(5, Some(2)), (2, 3));
    assert_eq!(overflow(2, None), (2, 0));
}

#[test]
fn lookup_offers_create_row_last_only_for_new_text() {
    let options = vec![option("ma", "Madrid")];
    assert_eq!(visible_rows(&options, "Oslo", true), vec![None]);
    assert_eq!(visible_rows(&options, "madrid", true), vec![Some(0)]);
}

#[test]
fn lookup_renders_combobox_and_chips() {
    let html = render(|| {
        rsx! {
            rv2_kit::components::multi_select_lookup::MultiSelectLookup {
                option_list: vec![option("a", "Alpha"), option("b", "Beta")],
                initial_selection: vec!["a".to_string()],
                start_open: true,
            }
        }
    });
    assert!(html.contains("role=\"combobox\""));
    assert!(html.contains("role=\"listbox\""));
    assert_eq!(html.matches("class=\"kit-msl__chip\"").count(), 1);
}

#[test]
fn multi_select_list_is_a_grid_of_whole_rows_that_snaps_between_them() {
    let css = include_str!("../../assets/multi-select-lookup.css");
    let list = css_block(css, "\n.kit-msl__list {");
    assert!(list.contains("grid-auto-rows: var(--kit-msl-unit)"));
    assert!(list.contains("max-height: calc(var(--kit-msl-unit) * 7 + 2px)"));
    assert!(list.contains("scroll-snap-type: y mandatory"));
    assert!(css.contains(".kit-msl__list > * { scroll-snap-align: start; }"));
}

fn grouped_person(value: &str, label: &str, group: &str) -> LookupOption {
    LookupOption {
        option_hint: Some("Role".into()),
        option_image: Some(OptionImage::Initials),
        option_group: Some(group.into()),
        match_terms: vec![label.to_lowercase()],
        ..LookupOption::new(value, label)
    }
}

fn grouped_approvers() -> Vec<LookupOption> {
    vec![
        grouped_person("ada", "Ada Lovelace", "Platform"),
        grouped_person("ben", "Ben Carter", "Platform"),
        grouped_person("cy", "Cy Mora", "Platform"),
        grouped_person("dana", "Dana Ruiz", "Support"),
        grouped_person("eli", "Eli Brandt", "Support"),
        grouped_person("farah", "Farah Nasser", "Operations"),
        grouped_person("gus", "Gus Holm", "Operations"),
    ]
}

fn open_list() -> String {
    render(|| {
        rsx! {
            MultiSelectLookup {
                option_list: grouped_approvers(),
                selected_values: Some(vec!["ben".to_string(), "dana".to_string()]),
                field_caption: Some("Approvers".to_string()),
                start_open: true,
            }
        }
    })
}

#[test]
fn approver_list_shows_group_headings_in_the_order_given() {
    let html = open_list();
    assert_eq!(html.matches("class=\"kit-msl__group\"").count(), 3);
    let platform = html.find("Platform").expect("Platform heading");
    let support = html.find("Support").expect("Support heading");
    let operations = html.find("Operations").expect("Operations heading");
    assert!(platform < support && support < operations);
}

#[test]
fn approver_rows_show_an_initials_tile_and_a_role_line() {
    let html = open_list();
    assert_eq!(html.matches("class=\"kit-msl__initials\"").count(), 7);
    assert_eq!(html.matches("class=\"kit-msl__hint\"").count(), 7);
}

#[test]
fn picked_approvers_carry_a_check_mark_and_the_foot_counts_them() {
    let html = open_list();
    assert_eq!(html.matches("class=\"kit-msl__check\"").count(), 2);
    assert!(html.contains("2 selected"));
    assert!(html.contains("class=\"kit-msl__key\""));
}

#[test]
fn approver_list_opens_with_no_row_active_and_no_create_row() {
    let html = open_list();
    assert!(!html.contains("data-active"));
    assert!(!html.contains("kit-msl__row--create"));
}

#[test]
fn create_row_is_offered_only_for_text_that_matches_no_option() {
    let options = grouped_approvers();
    assert!(create_offered(&options, "Oslo", true));
    assert!(!create_offered(&options, "ada lovelace", true));
    assert!(!create_offered(&options, "Oslo", false));
}

#[test]
fn approver_list_scrolls_inside_a_fixed_maximum_height() {
    let css = include_str!("../../assets/multi-select-lookup.css");
    let rule = css
        .lines()
        .find(|line| line.starts_with(".kit-msl__list {"))
        .expect("list rule");
    assert!(rule.contains("overflow: auto"));
}
