use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::access_grant_prompt::{
    AccessGrantPrompt, Decision, PermissionWindow, Requester, RiskLevel, allow_label,
    format_remaining, initials, is_expired, offered_windows, remaining_fraction, split_impact,
};

#[test]
fn destructive_risk_withholds_always_and_falls_back_to_once() {
    let all = [
        PermissionWindow::Once,
        PermissionWindow::Timed,
        PermissionWindow::Always,
    ];
    assert_eq!(
        offered_windows(RiskLevel::Destructive, &all),
        vec![PermissionWindow::Once, PermissionWindow::Timed]
    );
    assert_eq!(
        offered_windows(RiskLevel::Risky, &[PermissionWindow::Once]),
        vec![PermissionWindow::Once]
    );
    assert_eq!(
        offered_windows(RiskLevel::Destructive, &[PermissionWindow::Always]),
        vec![PermissionWindow::Once]
    );
}

#[test]
fn allow_label_names_the_duration() {
    assert_eq!(
        allow_label(PermissionWindow::Timed, 60),
        "Allow for one hour"
    );
    assert_eq!(
        allow_label(PermissionWindow::Timed, 90),
        "Allow for 90 minutes"
    );
    assert_eq!(allow_label(PermissionWindow::Once, 90), "Allow once");
}

#[test]
fn timed_grant_expires_strictly_after_valid_until() {
    let grant = Decision {
        allowed: true,
        window: PermissionWindow::Timed,
        decided_at: 100,
        valid_until: Some(200),
    };
    assert!(!is_expired(&grant, 200));
    assert!(is_expired(&grant, 201));
    assert_eq!(format_remaining(200 - 150), "50s left");
    assert_eq!(format_remaining(4_320), "1h 12m left");
    assert!((remaining_fraction(100, 200, 150) - 0.5).abs() < 1e-9);
}

#[test]
fn impact_rows_split_into_shown_and_hidden() {
    assert_eq!(split_impact(5, 3), (3, 2));
    assert_eq!(split_impact(2, 3), (2, 0));
    assert_eq!(initials("ada lovelace"), "AL");
}

#[test]
fn access_grant_waiting_card_names_requester_and_default_duration() {
    fn app() -> Element {
        rsx! {
            AccessGrantPrompt {
                requester: Requester { name: "Ada".into(), model_name: None, avatar: None },
                requested_action: "delete the staging bucket",
                risk_level: RiskLevel::Destructive,
                allowed_windows: vec![PermissionWindow::Once, PermissionWindow::Always],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("role=\"dialog\""));
    assert!(html.contains("Ada wants to delete the staging bucket"));
    assert!(html.contains("Allow once"));
    assert!(
        !html.contains("Always"),
        "destructive actions withhold the always window"
    );
}

#[test]
fn access_grant_single_window_has_no_duration_group() {
    fn app() -> Element {
        rsx! {
            AccessGrantPrompt {
                requester: Requester { name: "Ada".into(), model_name: None, avatar: None },
                requested_action: "read mail",
                allowed_windows: vec![PermissionWindow::Once],
            }
        }
    }
    assert!(!render(app).contains("kit-agp__choices"));
}
