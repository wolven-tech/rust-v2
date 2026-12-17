use crate::common::render;
use crate::css_rule;
use dioxus::prelude::*;
use rv2_kit::illustrations::integration_arc_flow::{
    Hub, Integration, IntegrationArcFlow, IntegrationStatus, pill_left_pct, spine_opacity,
};

const ARC_CSS: &str = include_str!("../../assets/integration-arc-flow.css");

#[test]
fn arc_slots_bow_from_the_centre_pill_outward() {
    assert_eq!(pill_left_pct(0), 56.7);
    assert_eq!(pill_left_pct(1), 61.0);
    assert_eq!(pill_left_pct(-1), 61.0);
    assert_eq!(pill_left_pct(2), 71.0);
    assert_eq!(spine_opacity(0), 1.0);
    assert_eq!(spine_opacity(1), 0.5);
    assert!(spine_opacity(2) < spine_opacity(1));
}

#[test]
fn arc_hub_spans_eight_to_forty_three_percent_and_is_centred_on_the_centre_pill() {
    let hub = css_rule(ARC_CSS, ".kit-arc__hub");
    assert!(hub.contains("left: 8%"));
    assert!(hub.contains("width: 35%"));
    assert!(hub.contains("top: 42.5%"));
    assert!(hub.contains("height: 15%"));
    assert!(ARC_CSS.contains("top: calc(42.5% + var(--s) * 26.5%)"));
}

#[test]
fn arc_kind_line_is_larger_than_the_name_line() {
    assert!(css_rule(ARC_CSS, ".kit-arc__kind").contains("font-size: var(--kit-text-sm)"));
    assert!(ARC_CSS.contains(".kit-arc__name {\n  font-size: var(--kit-text-xs);"));
}

#[test]
fn arc_guide_is_dashed_and_the_stage_is_the_card_with_no_inner_border() {
    assert!(css_rule(ARC_CSS, ".kit-arc__guide path").contains("stroke-dasharray"));
    assert!(!css_rule(ARC_CSS, ".kit-arc").contains("border:"));
}

fn arc_app() -> Element {
    let integration = |id: &str, label: &str| Integration {
        id: id.to_string(),
        label: label.to_string(),
        status: IntegrationStatus::Live,
        logo: None,
    };
    rsx! {
        IntegrationArcFlow {
            hub: Hub { title: "Analysis hub".to_string(), subtitle: "Every source in one view".to_string() },
            integrations: vec![
                integration("helpdesk", "Helpdesk"),
                integration("warehouse", "Warehouse"),
                integration("chat", "Chat"),
                integration("tracker", "Tracker"),
                integration("payments", "Payments"),
            ],
        }
    }
}

#[test]
fn arc_at_rest_has_five_slots_and_the_centre_pill_is_the_only_full_strength_one() {
    let html = render(arc_app);
    assert_eq!(html.matches("class=\"kit-arc__pill\"").count(), 5);
    assert_eq!(html.matches("data-centre=\"true\"").count(), 1);
    assert!(html.contains("left: 56.7%;"));
    assert!(html.contains("--o: 0.50;"));
    assert!(html.contains("--o: 0.33;"));
}
