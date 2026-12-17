use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::illustrations::inspected_agent_card_scene::{
    AgentCard, CardFooter, GhostCard, InspectSpeed, InspectStep, InspectedAgentCardScene,
    ROW_HEIGHTS_PX, avatar_letters, is_playing, row_centre, row_top, step_by, tick_ms,
};

#[test]
fn guide_centres_sit_on_each_row_in_order() {
    assert_eq!(row_top(0), 12);
    assert_eq!(row_top(1), 12 + 84 + 16);
    assert_eq!(row_centre(0), 12 + 84 / 2);
    assert!(row_centre(0) < row_centre(1) && row_centre(1) < row_centre(2));
    assert_eq!(ROW_HEIGHTS_PX.len(), 3);
    assert_eq!(avatar_letters("ledger reviewer"), "LR");
    assert_eq!(tick_ms(InspectSpeed::Slow), 2600);
    assert_eq!(step_by(0, 3, -1), 0);
    assert_eq!(step_by(1, 3, 5), 2);
}

#[test]
fn guide_holds_while_hovered_focused_pinned_hidden_or_reduced() {
    assert!(is_playing(true, false, false, false, true, true));
    assert!(!is_playing(true, true, false, false, true, true));
    assert!(!is_playing(true, false, true, false, true, true));
    assert!(!is_playing(true, false, false, true, true, true));
    assert!(!is_playing(true, false, false, false, false, true));
    assert!(!is_playing(true, false, false, false, true, false));
    assert!(!is_playing(false, false, false, false, true, true));
}

fn agent_card() -> AgentCard {
    AgentCard {
        title: "Patch writer".to_string(),
        model_label: "Large model".to_string(),
        status_label: "Running".to_string(),
        task_line: "Fix the broken link in the setup guide".to_string(),
        footer: CardFooter {
            cost_label: "$0.42".to_string(),
            time_label: "9 min".to_string(),
        },
    }
}

fn inspect_card_app() -> Element {
    rsx! {
        InspectedAgentCardScene {
            card: agent_card(),
            ghost: Some(GhostCard {
                title: "Export checker".to_string(),
                model_label: "Compact model".to_string(),
                status_label: "Done".to_string(),
                task_line: "Check the totals in the export file".to_string(),
                footer: CardFooter {
                    cost_label: "$0.18".to_string(),
                    time_label: "3 min".to_string(),
                },
            }),
            inspect_steps: vec![
                InspectStep { row_index: 0, note: "Header".to_string() },
                InspectStep { row_index: 2, note: "Footer".to_string() },
            ],
        }
    }
}

#[test]
fn inspected_card_has_three_rows_one_marker_and_one_tag_each_and_a_faded_card_above() {
    let html = render(inspect_card_app);
    assert!(html.contains("aria-hidden=\"true\""));
    assert_eq!(html.matches("class=\"kit-inspect__row").count(), 3);
    assert_eq!(html.matches("class=\"kit-inspect__marker\"").count(), 3);
    assert_eq!(html.matches("class=\"kit-inspect__tag\"").count(), 3);
    assert!(html.contains("Header") && html.contains("Task") && html.contains("Footer"));
    assert!(html.contains("Export checker"));
    assert!(html.contains("Patch writer"));
    assert!(html.contains("kit-inspect__ghost"));
    assert!(!html.contains("tabindex"));
}

#[test]
fn inspected_card_draws_one_focused_and_one_faded_agent_with_different_statuses() {
    let html = render(inspect_card_app);
    assert_eq!(html.matches("class=\"kit-inspect__ghost\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-inspect__card\"").count(), 1);
    assert!(html.contains("Running"));
    assert!(html.contains("Done"));
    assert!(html.contains("Patch writer") && html.contains("Export checker"));
}

#[test]
fn focused_header_row_carries_frame_tag_width_inset_gap_and_pointer() {
    let html = render(inspect_card_app);
    assert_eq!(html.matches("class=\"kit-inspect__frame").count(), 1);
    assert_eq!(html.matches("class=\"kit-inspect__width\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-inspect__inset\"").count(), 3);
    assert_eq!(html.matches("class=\"kit-inspect__gap\"").count(), 2);
    assert_eq!(html.matches("class=\"kit-inspect__pointer\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-inspect__spin\"").count(), 1);
}
