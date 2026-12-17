use crate::common::render;
use crate::names;
use dioxus::prelude::*;
use rv2_kit::screens::settings_profile::{
    ProfileRecord, SettingsProfile, WeekStart, at_limit, char_count, clip_to_limit, count_label,
    initials,
};

fn profile() -> ProfileRecord {
    ProfileRecord {
        first_name: "Decebal".into(),
        last_name: "Dobrica".into(),
        account_email: "decebal@example.com".into(),
        job_role: Some("Founder".into()),
        time_zone: "Europe/Bucharest".into(),
        week_start: WeekStart::Monday,
        personal_context: "I run a small product team.".into(),
        avatar_url: None,
        has_password: false,
    }
}

fn profile_with_docs_app() -> Element {
    rsx! {
        SettingsProfile {
            profile_record: profile(),
            role_options: vec![],
            timezone_options: vec![],
            docs_href: Some("https://docs.example.test/settings/profile".to_string()),
        }
    }
}

fn profile_without_docs_app() -> Element {
    rsx! { SettingsProfile { profile_record: profile(), role_options: vec![], timezone_options: vec![] } }
}

#[test]
fn profile_counts_and_limits_follow_the_spec() {
    assert_eq!(char_count("héllo"), 5);
    assert_eq!(count_label(12, 500), "12 / 500");
    assert!(at_limit(500, 500));
    assert!(!at_limit(499, 500));
    assert_eq!(clip_to_limit("abcdef", 3), "abc");
    assert_eq!(initials("ada", "lovelace"), "AL");
    assert_eq!(initials("ada", ""), "A");
    assert_eq!(WeekStart::Sunday.as_str(), "sunday");
}

#[test]
fn profile_renders_its_fields_and_password_note() {
    fn app() -> Element {
        rsx! { SettingsProfile { profile_record: profile(), role_options: names(&["Founder"]), timezone_options: names(&["Europe/Bucharest"]) } }
    }
    let html = render(app);
    assert!(html.contains("Decebal"));
    assert!(html.contains("Add password"));
    assert!(html.contains("role=\"status\""));
    assert!(html.contains("/ 500"));
}

#[test]
fn profile_loading_shows_shapes_and_no_figures() {
    fn app() -> Element {
        rsx! { SettingsProfile { profile_record: profile(), role_options: vec![], timezone_options: vec![], is_loading: true } }
    }
    let html = render(app);
    assert!(html.contains("aria-busy=\"true\""));
    assert!(html.contains("kit-set__skel"));
    assert!(!html.contains("Decebal"));
}

#[test]
fn settings_shell_has_no_docs_link_without_a_host_href() {
    let html = render(profile_without_docs_app);
    assert!(!html.contains("Documentation for"));
    assert!(!html.contains("/docs/settings/"));
}

#[test]
fn settings_shell_links_to_the_host_docs_href_when_given() {
    let html = render(profile_with_docs_app);
    assert!(html.contains("href=\"https://docs.example.test/settings/profile\""));
    assert!(html.contains("Documentation for Profile"));
}
