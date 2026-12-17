//! SSR and pure-logic checks for the agent clash map, run process lanes and the
//! interruptible answer stream. Interactions (pointer, focus, Escape, Stop,
//! Approve, Dismiss) are checked in the browser through the kit gallery.

use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::agents::agent_clash_map::{
    AgentClashMap, Clash, ClashWeight, Emphasis, Participant, Side, Target, agent_label,
    count_line, curve_path, emphasis, first_name, normalise, slot_centres, stage_height, sync_line,
};

fn person(id: &str, name: &str) -> Participant {
    Participant {
        id: id.to_string(),
        name: name.to_string(),
        note: None,
    }
}

fn side(participant: &str, agent: &str) -> Side {
    Side {
        participant_id: participant.to_string(),
        agent_name: agent.to_string(),
        harness_key: None,
    }
}

fn clash(id: &str, weight: ClashWeight, label: &str, sides: Vec<Side>) -> Clash {
    Clash {
        id: id.to_string(),
        weight,
        label: label.to_string(),
        summary: format!("{label} summary"),
        sides,
    }
}

#[test]
fn one_curve_per_clash_and_agent_pair_and_a_repeated_agent_counts_once() {
    let participants = vec![person("ana", "Ana Lee"), person("ben", "Ben Cole")];
    let clashes = vec![
        clash(
            "c1",
            ClashWeight::Decide,
            "Shared files",
            vec![
                side("ana", "Coder"),
                side("ana", "Coder"),
                side("ben", "Tester"),
            ],
        ),
        clash(
            "c2",
            ClashWeight::Faint,
            "Repeat",
            vec![side("ana", "Coder")],
        ),
    ];
    let map = normalise(&participants, &clashes);
    assert_eq!(map.edges.len(), 3);
    assert_eq!(map.agents.len(), 2);
    let html = render(|| {
        let participants = vec![person("ana", "Ana Lee"), person("ben", "Ben Cole")];
        let clashes = vec![
            clash(
                "c1",
                ClashWeight::Decide,
                "Shared files",
                vec![
                    side("ana", "Coder"),
                    side("ana", "Coder"),
                    side("ben", "Tester"),
                ],
            ),
            clash(
                "c2",
                ClashWeight::Faint,
                "Repeat",
                vec![side("ana", "Coder")],
            ),
        ];
        rsx! { AgentClashMap { participants, clashes } }
    });
    assert_eq!(html.matches("kit-acm__curve\"").count(), 3);
}

#[test]
fn unknown_side_is_dropped_and_a_clash_left_empty_is_not_rendered() {
    let participants = vec![person("ana", "Ana Lee")];
    let clashes = vec![
        clash(
            "ghost",
            ClashWeight::Notice,
            "Ghost",
            vec![side("nobody", "Bot")],
        ),
        clash(
            "real",
            ClashWeight::Notice,
            "Real",
            vec![side("ana", "Coder"), side("nobody", "Bot")],
        ),
    ];
    let map = normalise(&participants, &clashes);
    assert_eq!(map.clashes.len(), 1);
    assert_eq!(map.clashes[0].id, "real");
    assert_eq!(map.clashes[0].sides.len(), 1);
}

#[test]
fn a_participant_in_no_clash_is_listed_as_in_sync() {
    let html = render(|| {
        let participants = vec![person("ana", "Ana Lee"), person("ben", "Ben Cole")];
        let clashes = vec![clash(
            "c1",
            ClashWeight::Notice,
            "Files",
            vec![side("ana", "Coder")],
        )];
        rsx! { AgentClashMap { participants, clashes } }
    });
    assert!(html.contains("In sync: Ben Cole"));
    assert_eq!(sync_line(&[]), None);
}

#[test]
fn every_weight_is_named_by_its_word_and_the_legend_needs_clashes() {
    let html = render(|| {
        let participants = vec![person("ana", "Ana Lee")];
        let clashes = vec![
            clash(
                "c1",
                ClashWeight::Decide,
                "Files",
                vec![side("ana", "Coder")],
            ),
            clash("c2", ClashWeight::Faint, "Tone", vec![side("ana", "Coder")]),
        ];
        rsx! { AgentClashMap { participants, clashes } }
    });
    assert!(html.contains("Decide: needs a person now"));
    assert!(html.contains("Notice: a heads-up"));
    assert!(html.contains("Faint: background"));
    assert!(html.contains(">Decide<"));
    assert!(html.contains(">Faint<"));
}

#[test]
fn with_no_clashes_the_in_sync_message_shows_and_the_legend_does_not() {
    let html = render(|| {
        let participants = vec![person("ana", "Ana Lee")];
        rsx! { AgentClashMap { participants, clashes: Vec::new() } }
    });
    assert!(html.contains("Everyone is in sync."));
    assert!(!html.contains("Decide: needs a person now"));
    assert!(!html.contains("kit-acm__stage"));
}

#[test]
fn pointing_at_a_clash_lights_only_its_curves() {
    let focus = Target::Clash("c1".to_string());
    assert_eq!(
        emphasis(Some(&focus), "c1", &[("ana", "Coder")]),
        Emphasis::Full
    );
    assert_eq!(
        emphasis(Some(&focus), "c2", &[("ana", "Coder")]),
        Emphasis::Faded
    );
    assert_eq!(emphasis(None, "c2", &[("ana", "Coder")]), Emphasis::Normal);
    let agent = Target::Agent("ana".to_string(), "Coder".to_string());
    assert_eq!(
        emphasis(Some(&agent), "c2", &[("ana", "Coder")]),
        Emphasis::Full
    );
    assert_eq!(
        emphasis(Some(&agent), "c2", &[("ben", "Tester")]),
        Emphasis::Faded
    );
}

#[test]
fn first_name_is_the_first_word_with_a_letter() {
    assert_eq!(first_name("🚀 Ana Lee"), "Ana");
    assert_eq!(first_name("→Ana"), "Ana");
    assert_eq!(first_name("  Mo  "), "Mo");
    assert_eq!(first_name("123"), "123");
}

#[test]
fn chips_keep_their_rows_and_the_card_wording_reads_plainly() {
    let height = stage_height(3, 2, 2, 0.0);
    assert_eq!(height, 3.0 * 64.0 + 24.0);
    let centres = slot_centres(3, height);
    assert!(centres.windows(2).all(|pair| pair[1] - pair[0] >= 64.0));
    assert_eq!(stage_height(1, 0, 1, 400.0), 400.0);
    assert_eq!(count_line(1), "1 clash");
    assert_eq!(
        agent_label("Ana Lee", "Coder", 2),
        "Ana Lee, Coder, 2 clashes"
    );
    assert_eq!(
        curve_path(28.0, 10.0, 50.0, 20.0),
        "M 28 10 C 39 10 39 20 50 20"
    );
}

#[test]
fn chip_is_a_labelled_button_and_the_agent_name_is_in_its_card() {
    let html = render(|| {
        let participants = vec![person("ana", "Ana Lee")];
        let clashes = vec![clash(
            "c1",
            ClashWeight::Notice,
            "Files",
            vec![side("ana", "Coder")],
        )];
        rsx! { AgentClashMap { participants, clashes } }
    });
    assert!(html.contains("aria-label=\"Ana Lee, Coder, 1 clash\""));
    assert!(html.contains("aria-expanded=\"false\""));
}

#[test]
fn clash_map_reduced_motion_block_removes_all_motion() {
    let css = include_str!("../../assets/agent-clash-map.css");
    let block = css
        .split("@media (prefers-reduced-motion: reduce)")
        .nth(1)
        .expect("reduced-motion block");
    assert!(block.contains(".kit-acm__curve"));
    assert!(block.contains(".kit-acm__badge"));
    assert!(block.contains("animation: none"));
}
