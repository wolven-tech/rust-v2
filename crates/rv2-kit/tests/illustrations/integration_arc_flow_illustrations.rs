use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::illustrations::integration_arc_flow::{
    Hub, Integration, IntegrationArcFlow, IntegrationStatus, slot_for, slot_offset, spine_opacity,
};

#[test]
fn spine_turns_one_slot_at_a_time_and_wraps() {
    assert_eq!(slot_for(0, 5, 0), 0);
    assert_eq!(slot_for(0, 5, 4), 4);
    assert_eq!(slot_for(4, 5, 1), 0);
}

#[test]
fn centre_pill_is_full_strength_and_the_rest_fade_with_distance() {
    assert_eq!(slot_offset(2, 5), 0);
    assert_eq!(slot_offset(0, 5), -2);
    assert_eq!(slot_offset(4, 5), 2);
    assert_eq!(spine_opacity(0), 1.0);
    assert!(spine_opacity(1) > spine_opacity(2));
    assert_eq!(spine_opacity(-1), spine_opacity(1));
}

fn integration(id: &str, label: &str, status: IntegrationStatus) -> Integration {
    Integration {
        id: id.to_string(),
        label: label.to_string(),
        status,
        logo: None,
    }
}

fn spine_app() -> Element {
    rsx! {
        IntegrationArcFlow {
            hub: Hub {
                title: "Analysis hub".to_string(),
                subtitle: "Every source in one view".to_string(),
            },
            integrations: vec![
                integration("helpdesk", "Helpdesk", IntegrationStatus::Live),
                integration("warehouse", "Warehouse", IntegrationStatus::Live),
                integration("chat", "Chat", IntegrationStatus::Live),
                integration("tracker", "Tracker", IntegrationStatus::Live),
                integration("payments", "Payments", IntegrationStatus::Live),
            ],
        }
    }
}

#[test]
fn spine_has_five_pills_one_centre_one_hub_and_one_dashed_guide_and_no_beam_at_rest() {
    let html = render(spine_app);
    assert_eq!(html.matches("class=\"kit-arc__pill\"").count(), 5);
    assert_eq!(html.matches("data-centre=\"true\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-arc__beam\"").count(), 0);
    assert_eq!(html.matches("class=\"kit-arc__hub\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-arc__guide\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-arc__kind\"").count(), 5);
    assert_eq!(html.matches("Connector").count(), 5);
    assert!(html.contains("--s: 0;"));
    assert!(html.contains("--s: -2;"));
    assert!(html.contains("--s: 2;"));
    assert!(html.contains("Analysis hub"));
}

fn arc_app() -> Element {
    rsx! {
        IntegrationArcFlow {
            hub: Hub {
                title: "Revenue analysis".to_string(),
                subtitle: "One view across tools".to_string(),
            },
            integrations: vec![
                integration("crm", "CRM", IntegrationStatus::Live),
                integration("billing", "Billing", IntegrationStatus::Paused),
                integration("support", "Support", IntegrationStatus::Live),
            ],
        }
    }
}

#[test]
fn arc_is_a_labelled_group_with_one_pill_per_integration() {
    let html = render(arc_app);
    assert!(html.contains("aria-label=\"Integrations feeding one analysis\""));
    assert_eq!(html.matches("class=\"kit-arc__pill\"").count(), 3);
    assert!(html.contains("data-status=\"paused\""));
    assert!(!html.contains("<button"));
    assert!(html.contains("Revenue analysis"));
}

fn arc_interactive_app() -> Element {
    rsx! {
        IntegrationArcFlow {
            hub: Hub {
                title: "Revenue analysis".to_string(),
                subtitle: "One view across tools".to_string(),
            },
            integrations: vec![integration("crm", "CRM", IntegrationStatus::Live)],
            on_toggle: |_| {},
        }
    }
}

#[test]
fn interactive_arc_pills_are_named_buttons() {
    let html = render(arc_interactive_app);
    assert!(html.contains("aria-label=\"CRM integration, live\""));
    assert!(html.contains("<button"));
}
