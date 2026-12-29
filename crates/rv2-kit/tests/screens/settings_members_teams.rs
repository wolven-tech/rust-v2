use crate::common::render;
use crate::{members, names};
use dioxus::prelude::*;
use rv2_kit::screens::settings_members_teams::{
    HeaderState, RoleFilter, Seats, SettingsMembersTeams, Team, count_words, filter_members,
    header_state, indeterminate_js, range_between, usage_percent,
};

fn members_app() -> Element {
    rsx! {
        SettingsMembersTeams {
            member_list: members(),
            team_list: vec![Team { id: "t1".into(), display_name: "Core".into(), member_ids: vec!["m1".into(), "m2".into()] }],
            seats: Seats { used: 4, total: 10 },
            current_user_id: "m1".to_string(),
        }
    }
}

fn members_loading_app() -> Element {
    rsx! {
        SettingsMembersTeams {
            member_list: members(),
            team_list: vec![],
            seats: Seats { used: 4, total: 10 },
            current_user_id: "m1".to_string(),
            is_loading: true,
        }
    }
}

#[test]
fn members_roles_and_filters_match_the_spec() {
    let all = members();
    assert_eq!(filter_members(&all, RoleFilter::Member, "").len(), 2);
    assert_eq!(filter_members(&all, RoleFilter::All, "mira").len(), 1);
    assert_eq!(
        filter_members(&all, RoleFilter::All, "example.com").len(),
        4
    );
    let order = names(&["m1", "m2", "m3", "m4"]);
    assert_eq!(
        range_between(&order, "m2", "m4"),
        names(&["m2", "m3", "m4"])
    );
    assert_eq!(
        range_between(&order, "m4", "m2"),
        names(&["m2", "m3", "m4"])
    );
    assert_eq!(header_state(2, 4), HeaderState::Some);
    assert_eq!(header_state(4, 4), HeaderState::All);
    assert_eq!(header_state(0, 4), HeaderState::None);
    assert_eq!(count_words(2), "two");
    assert_eq!(count_words(12), "12");
    assert_eq!(usage_percent(0.426), 43);
}

#[test]
fn members_renders_you_disabled_and_teams() {
    let html = render(members_app);
    assert!(html.contains("(You)"));
    assert!(html.contains("Role for Ada. Disabled: you cannot change your own role."));
    assert!(html.contains("Invited"));
    assert!(html.contains("role=\"tab\""));
}

#[test]
fn members_loading_shows_shapes() {
    let html = render(members_loading_app);
    assert!(html.contains("aria-busy=\"true\""));
    assert!(!html.contains("Grace"));
}

#[test]
fn members_row_more_buttons_are_named_for_each_member() {
    let html = render(members_app);
    assert!(html.contains("aria-label=\"Actions for Ada\""));
    assert!(html.contains("aria-label=\"Actions for Grace\""));
    assert!(html.contains("aria-label=\"Actions for Mira\""));
}

#[test]
fn the_header_mixed_state_follows_this_table_not_every_checkbox_on_the_page() {
    let some = indeterminate_js("kit-1-select-all", HeaderState::Some);
    assert!(!some.contains("querySelectorAll"), "{some}");
    assert!(some.contains("\"kit-1-select-all\""));
    assert!(some.contains("el.indeterminate = true"));
    assert!(indeterminate_js("x", HeaderState::All).contains("el.indeterminate = false"));
}
