use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::trust_level_selector::{
    Capability, RiskClass, TrustLevelSelector, clamp_level, needs_confirmation, step_level,
};

fn cap(id: &str, risk: RiskClass) -> Capability {
    Capability {
        id: id.into(),
        capability_name: id.into(),
        capability_note: None,
        risk_class: risk,
        capability_mark: None,
    }
}

#[test]
fn needs_confirmation_follows_level_and_pins_table() {
    let risks = [
        RiskClass::Routine,
        RiskClass::Sensitive,
        RiskClass::Irreversible,
    ];
    let pins: Vec<Vec<String>> = vec![vec![], vec!["c".to_string()]];
    for level in 0..=2_u8 {
        for risk in risks {
            for pinned in &pins {
                let capability = cap("c", risk);
                let expected = if pinned.contains(&"c".to_string()) {
                    true
                } else {
                    match level {
                        0 => true,
                        1 => risk != RiskClass::Routine,
                        _ => false,
                    }
                };
                assert_eq!(
                    needs_confirmation(&capability, level, pinned),
                    expected,
                    "level {level} risk {risk:?}"
                );
            }
        }
    }
}

#[test]
fn level_steps_wrap_at_both_ends() {
    assert_eq!(step_level(0, -1), 2);
    assert_eq!(step_level(2, 1), 0);
    assert_eq!(clamp_level(9), 0);
}

#[test]
fn trust_selector_renders_level_radios_and_count_line() {
    fn app() -> Element {
        rsx! {
            TrustLevelSelector {
                capabilities: vec![cap("read", RiskClass::Routine), cap("wire", RiskClass::Irreversible)],
                policy_level: 1u8,
            }
        }
    }
    let html = render(app);
    assert!(html.contains("role=\"radiogroup\""));
    assert!(html.contains("1 run without confirmation, 1 need confirmation"));
}
