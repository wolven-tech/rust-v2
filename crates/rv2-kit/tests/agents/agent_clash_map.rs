//! SSR and pure-logic checks for the agent clash map: the gallery data (eight
//! people, nine chips, eight clashes, sixteen curves), the badge spacing in the
//! centre column, and the narrow-layout geometry that the stylesheet encodes.
//! Interactions (pointer, focus, Escape) are checked in the browser through the
//! kit gallery.

use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::agents::agent_clash_map::{
    AgentClashMap, Clash, ClashWeight, Emphasis, Participant, Side, Target, accent_slot,
    agent_label, count_line, curve_path, emphasis, first_name, left_count, normalise, slot_centres,
    stage_height, sync_line,
};

const ACM_CSS: &str = include_str!("../../assets/agent-clash-map.css");

fn person(id: &str, name: &str) -> Participant {
    Participant {
        id: id.to_string(),
        name: name.to_string(),
        note: None,
    }
}

fn side(participant: &str, agent: &str, harness: Option<&str>) -> Side {
    Side {
        participant_id: participant.to_string(),
        agent_name: agent.to_string(),
        harness_key: harness.map(str::to_string),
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

/// The gallery's demo data, mirrored here so the structure can be checked
/// without the example crate.
fn gallery_participants() -> Vec<Participant> {
    vec![
        person("ana", "Ana Cruz"),
        person("mira", "Mira Okafor"),
        person("dev", "Dev Patel"),
        person("ivo", "Ivo Lind"),
        person("sol", "Sol Varga"),
        person("lee", "Lee Park"),
        person("rui", "Rui Santos"),
        person("yuki", "Yuki Tanaka"),
    ]
}

fn gallery_clashes() -> Vec<Clash> {
    vec![
        clash(
            "files",
            ClashWeight::Decide,
            "Shared files",
            vec![
                side("ana", "Coder", Some("cli")),
                side("sol", "Docs writer", None),
            ],
        ),
        clash(
            "overwrite",
            ClashWeight::Decide,
            "Overwrite risk",
            vec![
                side("ivo", "Migrator", Some("cli")),
                side("rui", "Fixer", Some("cloud")),
            ],
        ),
        clash(
            "refund",
            ClashWeight::Notice,
            "Contradiction",
            vec![
                side("mira", "Release bot", Some("cloud")),
                side("lee", "Billing bot", Some("cli")),
            ],
        ),
        clash(
            "same-files",
            ClashWeight::Notice,
            "Same files",
            vec![
                side("ana", "Reviewer", Some("cli")),
                side("lee", "Tester", Some("cli")),
            ],
        ),
        clash(
            "retry",
            ClashWeight::Notice,
            "Duplicate fix",
            vec![
                side("dev", "Tester", Some("cli")),
                side("rui", "Fixer", Some("cloud")),
            ],
        ),
        clash(
            "plan",
            ClashWeight::Notice,
            "Stale plan",
            vec![
                side("ivo", "Migrator", Some("cli")),
                side("lee", "Tester", Some("cli")),
            ],
        ),
        clash(
            "guide",
            ClashWeight::Faint,
            "Same work",
            vec![
                side("dev", "Tester", Some("cli")),
                side("sol", "Docs writer", None),
            ],
        ),
        clash(
            "tests",
            ClashWeight::Faint,
            "Same tests",
            vec![
                side("mira", "Release bot", Some("cloud")),
                side("rui", "Fixer", Some("cloud")),
            ],
        ),
    ]
}

fn gallery() -> Element {
    let participants = gallery_participants();
    let clashes = gallery_clashes();
    rsx! { AgentClashMap { participants, clashes, min_height: 340 } }
}

#[test]
fn gallery_map_draws_nine_chips_five_on_the_left_and_four_on_the_right() {
    let html = render(gallery);
    assert_eq!(html.matches("class=\"kit-acm__chip\"").count(), 9);
    assert_eq!(html.matches("data-side=\"left\"").count(), 5);
    assert_eq!(html.matches("data-side=\"right\"").count(), 4);
}

#[test]
fn gallery_map_draws_eight_badges_and_sixteen_curves() {
    let html = render(gallery);
    assert_eq!(html.matches("class=\"kit-acm__badge\"").count(), 8);
    assert_eq!(html.matches("class=\"kit-acm__curve\"").count(), 16);
}

#[test]
fn each_badge_joins_one_left_chip_and_one_right_chip_and_a_repeated_chip_draws_one_curve_per_clash()
{
    let map = normalise(&gallery_participants(), &gallery_clashes());
    let left = left_count(map.agents.len());
    for clash in 0..map.clashes.len() {
        let agents = map.clash_agents(clash);
        let id = &map.clashes[clash].id;
        assert_eq!(agents.iter().filter(|&&a| a < left).count(), 1, "{id}");
        assert_eq!(agents.iter().filter(|&&a| a >= left).count(), 1, "{id}");
    }
    let rui = map.agent_index("rui", "Fixer").expect("Rui's chip exists");
    assert_eq!(map.agent_clashes(rui).len(), 3);
}

#[test]
fn no_two_badges_sit_level_in_the_centre_column() {
    let map = normalise(&gallery_participants(), &gallery_clashes());
    let chips = map.agents.len();
    let height = stage_height(
        left_count(chips),
        chips - left_count(chips),
        map.clashes.len(),
        0.0,
    );
    let centres = slot_centres(map.clashes.len(), height);
    const BADGE_PX: f64 = 28.0;
    assert!(centres.windows(2).all(|pair| pair[1] - pair[0] >= BADGE_PX));
}

#[test]
fn yuki_appears_only_in_the_in_sync_line() {
    let map = normalise(&gallery_participants(), &gallery_clashes());
    assert_eq!(map.in_sync, vec!["Yuki Tanaka".to_string()]);
    let html = render(gallery);
    assert!(html.contains("In sync: Yuki Tanaka"));
    assert_eq!(html.matches("Yuki").count(), 1);
}

#[test]
fn each_badge_carries_its_weight_word_and_the_legend_lists_all_three() {
    let html = render(gallery);
    assert_eq!(html.matches("class=\"kit-acm__weight\">").count(), 8);
    assert!(html.contains("class=\"kit-acm__weight\">Decide<"));
    assert!(html.contains("class=\"kit-acm__weight\">Notice<"));
    assert!(html.contains("class=\"kit-acm__weight\">Faint<"));
    assert!(html.contains("Decide: needs a person now"));
    assert!(html.contains("Notice: a heads-up"));
    assert!(html.contains("Faint: background"));
}

#[test]
fn narrow_stylesheet_puts_badges_in_the_right_half_beside_forty_six_percent_chips() {
    let css = ACM_CSS;
    assert!(css.contains(".kit-acm__stage[data-narrow=\"true\"] .kit-acm__chip { width: 46%;"));
    assert!(css.contains("left: 54%; right: auto;"));
    assert!(css.contains("width: 46%; max-width: 46%;"));
}

#[test]
fn identity_slots_stay_within_the_six_kit_identities() {
    for key in ["cli", "cloud", "Docs writer", "Release bot", "", "🚀"] {
        let slot = accent_slot(key);
        assert!((1..=6).contains(&slot), "slot {slot} for {key:?}");
    }
    assert_eq!(accent_slot("cli"), 1);
}

/// Two clashes: one naming the same agent twice, one naming a single agent.
fn repeated_agent() -> (Vec<Participant>, Vec<Clash>) {
    let participants = vec![person("ana", "Ana Lee"), person("ben", "Ben Cole")];
    let clashes = vec![
        clash(
            "c1",
            ClashWeight::Decide,
            "Shared files",
            vec![
                side("ana", "Coder", None),
                side("ana", "Coder", None),
                side("ben", "Tester", None),
            ],
        ),
        clash(
            "c2",
            ClashWeight::Faint,
            "Repeat",
            vec![side("ana", "Coder", None)],
        ),
    ];
    (participants, clashes)
}

#[test]
fn one_curve_per_clash_and_agent_pair_and_a_repeated_agent_counts_once() {
    let (participants, clashes) = repeated_agent();
    let map = normalise(&participants, &clashes);
    assert_eq!(map.edges.len(), 3);
    assert_eq!(map.agents.len(), 2);
    let html = render(|| {
        let (participants, clashes) = repeated_agent();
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
            vec![side("nobody", "Bot", None)],
        ),
        clash(
            "real",
            ClashWeight::Notice,
            "Real",
            vec![side("ana", "Coder", None), side("nobody", "Bot", None)],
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
            vec![side("ana", "Coder", None)],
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
                vec![side("ana", "Coder", None)],
            ),
            clash(
                "c2",
                ClashWeight::Faint,
                "Tone",
                vec![side("ana", "Coder", None)],
            ),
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
            vec![side("ana", "Coder", None)],
        )];
        rsx! { AgentClashMap { participants, clashes } }
    });
    assert!(html.contains("aria-label=\"Ana Lee, Coder, 1 clash\""));
    assert!(html.contains("aria-expanded=\"false\""));
}

#[test]
fn clash_map_reduced_motion_block_removes_all_motion() {
    let css = ACM_CSS;
    let block = css
        .split("@media (prefers-reduced-motion: reduce)")
        .nth(1)
        .expect("reduced-motion block");
    assert!(block.contains(".kit-acm__curve"));
    assert!(block.contains(".kit-acm__badge"));
    assert!(block.contains("animation: none"));
}
