use rv2_ui::ad_coordinator::{AdAudience, AdCoordinator, AdProvider, RequestFailed};
use rv2_ui::ad_gate::SlotState;
use serde_json::json;

#[derive(Default)]
struct FakeProvider {
    events: Vec<String>,
    fail: bool,
}

impl AdProvider for FakeProvider {
    fn request(&mut self, generation: u64) -> Result<(), RequestFailed> {
        self.events.push(format!("request:{generation}"));
        if self.fail {
            Err(RequestFailed)
        } else {
            Ok(())
        }
    }
    fn show(&mut self, generation: u64) {
        self.events.push(format!("show:{generation}"));
    }
    fn remove(&mut self) {
        self.events.push("remove".into());
    }
}

fn permitted() -> serde_json::Value {
    json!({"gdprApplies": true, "cmpStatus": "loaded", "eventStatus": "tcloaded",
        "tcString": "test-only", "vendor": {"consents": {"755": true}},
        "purpose": {"consents": {"1": true, "3": true, "4": true}}})
}

#[test]
fn disabled_and_refusal_never_send_a_request() {
    let mut disabled = AdCoordinator::new(false, AdAudience::Adult, FakeProvider::default());
    disabled.consent_update(&permitted(), true);
    assert!(disabled.into_provider().events.is_empty());
    let mut denied = AdCoordinator::new(true, AdAudience::Adult, FakeProvider::default());
    denied.consent_update(&permitted(), false);
    assert_eq!(denied.into_provider().events, ["remove"]);
}

#[test]
fn withdrawal_removes_and_late_fill_cannot_reshow() {
    let mut coordinator = AdCoordinator::new(true, AdAudience::Adult, FakeProvider::default());
    coordinator.consent_update(&permitted(), true);
    assert_eq!(coordinator.state(), SlotState::Loading(1));
    coordinator.consent_update(&permitted(), false);
    coordinator.ad_status(1, "filled");
    assert_eq!(coordinator.state(), SlotState::Hidden);
    assert_eq!(coordinator.into_provider().events, ["request:1", "remove"]);
}

#[test]
fn fill_shows_and_no_fill_removes_without_repeated_request() {
    let mut filled = AdCoordinator::new(true, AdAudience::Adult, FakeProvider::default());
    filled.consent_update(&permitted(), true);
    filled.ad_status(1, "filled");
    assert_eq!(filled.state(), SlotState::Filled(1));
    assert_eq!(filled.into_provider().events, ["request:1", "show:1"]);
    for status in ["unfilled", "unfill-optimized", "error"] {
        let mut empty = AdCoordinator::new(true, AdAudience::Adult, FakeProvider::default());
        empty.consent_update(&permitted(), true);
        empty.ad_status(1, status);
        assert_eq!(empty.state(), SlotState::Hidden);
        empty.consent_update(&permitted(), true);
        assert_eq!(empty.into_provider().events, ["request:1", "remove"]);
    }
}

#[test]
fn failed_start_removes_slot() {
    let mut coordinator = AdCoordinator::new(
        true,
        AdAudience::Adult,
        FakeProvider {
            fail: true,
            ..Default::default()
        },
    );
    coordinator.consent_update(&permitted(), true);
    assert_eq!(coordinator.into_provider().events, ["request:1", "remove"]);
}

#[test]
fn child_directed_content_never_requests_personalized_ads() {
    let mut coordinator =
        AdCoordinator::new(true, AdAudience::ChildDirected, FakeProvider::default());
    coordinator.consent_update(&permitted(), true);
    coordinator.ad_status(1, "filled");
    assert_eq!(coordinator.state(), SlotState::Hidden);
    assert_eq!(coordinator.into_provider().events, ["remove"]);
}
