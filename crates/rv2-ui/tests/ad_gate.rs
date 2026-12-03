use rv2_ui::ad_gate::{AdGate, SlotState, google_personalized_consent};
use serde_json::json;

fn consent() -> serde_json::Value {
    json!({"gdprApplies": true, "cmpStatus": "loaded", "eventStatus": "tcloaded",
        "tcString": "test-only", "vendor": {"consents": {"755": true}},
        "purpose": {"consents": {"1": true, "3": true, "4": true}}})
}

#[test]
fn unknown_failed_and_incomplete_cmp_signals_are_not_permission() {
    let data = consent();
    assert!(google_personalized_consent(&data, true));
    assert!(!google_personalized_consent(&data, false));
    for (key, value) in [
        ("gdprApplies", json!(null)),
        ("cmpStatus", json!("loading")),
        ("eventStatus", json!("cmpuishown")),
        ("tcString", json!("")),
    ] {
        let mut changed = data.clone();
        changed[key] = value;
        assert!(!google_personalized_consent(&changed, true));
    }
    for path in [
        ("vendor", "755"),
        ("purpose", "1"),
        ("purpose", "3"),
        ("purpose", "4"),
    ] {
        let mut changed = data.clone();
        changed[path.0]["consents"][path.1] = json!(false);
        assert!(!google_personalized_consent(&changed, true));
    }
}

#[test]
fn disabled_and_refused_never_request_a_slot() {
    let mut disabled = AdGate::new(false);
    assert_eq!(disabled.consent_changed(true), None);
    assert_eq!(disabled.state(), SlotState::Hidden);
    let mut gate = AdGate::new(true);
    assert_eq!(gate.consent_changed(false), None);
    assert_eq!(gate.state(), SlotState::Hidden);
}

#[test]
fn withdrawal_removes_slot_and_discards_late_fill() {
    let mut gate = AdGate::new(true);
    let first = gate.consent_changed(true).unwrap();
    gate.consent_changed(false);
    gate.ad_status(first, "filled");
    assert_eq!(gate.state(), SlotState::Hidden);
    let second = gate.consent_changed(true).unwrap();
    gate.ad_status(first, "filled");
    assert_eq!(gate.state(), SlotState::Loading(second));
    gate.ad_status(second, "filled");
    assert_eq!(gate.state(), SlotState::Filled(second));
    gate.consent_changed(false);
    assert_eq!(gate.state(), SlotState::Hidden);
}

#[test]
fn no_fill_and_errors_hide_the_slot() {
    for status in ["unfilled", "unfill-optimized", "error"] {
        let mut gate = AdGate::new(true);
        let generation = gate.consent_changed(true).unwrap();
        gate.ad_status(generation, status);
        assert_eq!(gate.state(), SlotState::Hidden);
        assert_eq!(gate.consent_changed(true), None);
    }
}
