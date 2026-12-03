use crate::ad_gate::{AdGate, SlotState, google_personalized_consent};
use serde_json::Value;

/// The provider could not start an ad request; the coordinator removes the slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestFailed;

pub trait AdProvider {
    fn request(&mut self, generation: u64) -> Result<(), RequestFailed>;
    fn show(&mut self, generation: u64);
    fn remove(&mut self);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AdAudience {
    Adult,
    ChildDirected,
}

pub struct AdCoordinator<P> {
    gate: AdGate,
    audience: AdAudience,
    provider: P,
}

impl<P: AdProvider> AdCoordinator<P> {
    pub fn new(enabled: bool, audience: AdAudience, provider: P) -> Self {
        Self {
            gate: AdGate::new(enabled),
            audience,
            provider,
        }
    }

    pub fn consent_update(&mut self, data: &Value, success: bool) {
        let allowed =
            self.audience == AdAudience::Adult && google_personalized_consent(data, success);
        let generation = self.gate.consent_changed(allowed);
        if !allowed {
            self.provider.remove();
        }
        if let Some(generation) = generation
            && self.provider.request(generation).is_err()
        {
            self.gate.ad_status(generation, "error");
            self.provider.remove();
        }
    }

    pub fn ad_status(&mut self, generation: u64, status: &str) {
        let before = self.gate.state();
        self.gate.ad_status(generation, status);
        match (before, self.gate.state()) {
            (SlotState::Loading(_), SlotState::Filled(id)) => self.provider.show(id),
            (SlotState::Loading(_), SlotState::Hidden) => self.provider.remove(),
            _ => {}
        }
    }

    pub fn state(&self) -> SlotState {
        self.gate.state()
    }

    pub fn into_provider(self) -> P {
        self.provider
    }
}
