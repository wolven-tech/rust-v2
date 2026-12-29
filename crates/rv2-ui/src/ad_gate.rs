use serde_json::Value;

const GOOGLE_VENDOR_ID: &str = "755";

/// Conservative local prerequisite for a personalized AdSense request.
/// A certified CMP and the provider still own signal validity and compliance.
pub fn google_personalized_consent(data: &Value, success: bool) -> bool {
    if !success
        || data.get("gdprApplies").and_then(Value::as_bool) != Some(true)
        || data.get("cmpStatus").and_then(Value::as_str) != Some("loaded")
        || !matches!(
            data.get("eventStatus").and_then(Value::as_str),
            Some("tcloaded" | "useractioncomplete")
        )
        || data
            .get("tcString")
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
    {
        return false;
    }
    let consent = |path: &[&str]| {
        path.iter()
            .try_fold(data, |value, key| value.get(*key))
            .and_then(Value::as_bool)
            == Some(true)
    };
    consent(&["vendor", "consents", GOOGLE_VENDOR_ID])
        && ["1", "3", "4"]
            .iter()
            .all(|purpose| consent(&["purpose", "consents", purpose]))
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SlotState {
    #[default]
    Hidden,
    Loading(u64),
    Filled(u64),
}

#[derive(Debug, Default)]
pub struct AdGate {
    enabled: bool,
    consent: bool,
    generation: u64,
    slot: SlotState,
}

impl AdGate {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            ..Self::default()
        }
    }

    pub fn state(&self) -> SlotState {
        self.slot
    }

    /// Returns a new request generation, or invalidates any outstanding slot.
    pub fn consent_changed(&mut self, allowed: bool) -> Option<u64> {
        let was_allowed = self.consent;
        self.consent = allowed;
        if !self.enabled || !allowed {
            self.generation = self.generation.wrapping_add(1);
            self.slot = SlotState::Hidden;
            return None;
        }
        if was_allowed {
            return None;
        }
        self.generation = self.generation.wrapping_add(1);
        self.slot = SlotState::Loading(self.generation);
        Some(self.generation)
    }

    /// Accept only the completion of the currently authorized request.
    pub fn ad_status(&mut self, generation: u64, status: &str) {
        if !self.enabled || !self.consent || self.state() != SlotState::Loading(generation) {
            return;
        }
        match status {
            "filled" => self.slot = SlotState::Filled(generation),
            "unfilled" | "unfill-optimized" | "error" => self.slot = SlotState::Hidden,
            _ => {}
        }
    }
}
