//! Live voice call card: pure logic, and SSR renders of the main phases.

use crate::common::{count, render};
use dioxus::prelude::*;
use rv2_kit::components::live_voice_call_card::{
    Agent, Budget, CallPhase, LANE_BARS, Latency, Levels, LiveVoiceCallCard, SettingsItem,
    SettingsSection, Speaker, Stage, Turn, announcement, bar_percent, budget_verdict, checked_now,
    count_value, format_clock, headline_label, latest_response, median, push_sample, response_of,
    share_percent, stage_spans, toggle_checked, verdict_text, word_progress,
};
use std::collections::BTreeMap;

fn relay() -> Agent {
    Agent {
        id: "relay-support".into(),
        name: "Relay".into(),
        color: Some(3),
    }
}

fn latency(endpoint: u64, transcribe: u64, model: u64, voice: u64, network: u64) -> Latency {
    Latency {
        endpoint,
        transcribe,
        model,
        voice,
        network,
    }
}

/// Five turns: the person opens, the agent answers, and the person asks again.
fn call_turns() -> Vec<Turn> {
    vec![
        Turn::agent(
            "t1",
            "Hello, this is Relay. What can I help with?",
            640,
            latency(120, 150, 240, 80, 50),
        ),
        Turn::person("t2", "Invoice 2291 shows two charges on one day."),
        Turn::agent(
            "t3",
            "I see both. The second is a retry of a timed-out payment and is still pending.",
            1180,
            latency(210, 240, 390, 170, 170),
        ),
        Turn::person("t4", "Will the duplicate drop off my card by itself?"),
    ]
}

fn no_settings() -> Vec<SettingsSection> {
    Vec::new()
}

fn listening_app() -> Element {
    rsx! {
        LiveVoiceCallCard {
            agent: relay(),
            subtitle: Some("Invoice question".to_string()),
            person_name: "Dana",
            phase: CallPhase::Listening,
            turns: call_turns(),
            levels: Levels { person: 0.4, agent: 0.0 },
            started_at_ms: 1_000_000u64,
            budget_ms: 900u64,
            clock_ms: 1_214_000u64,
            settings: no_settings(),
        }
    }
}

fn thinking_app() -> Element {
    rsx! {
        LiveVoiceCallCard {
            agent: relay(),
            person_name: "Dana",
            phase: CallPhase::Thinking,
            turns: call_turns(),
            started_at_ms: 1_000_000u64,
            budget_ms: 900u64,
            clock_ms: 1_214_000u64,
        }
    }
}

fn connecting_app() -> Element {
    rsx! {
        LiveVoiceCallCard {
            agent: relay(),
            person_name: "Dana",
            phase: CallPhase::Connecting,
            started_at_ms: 1_000_000u64,
            budget_ms: 900u64,
            clock_ms: 1_000_000u64,
        }
    }
}

fn ended_paused_app() -> Element {
    rsx! {
        LiveVoiceCallCard {
            agent: relay(),
            person_name: "Dana",
            phase: CallPhase::Ended,
            turns: call_turns(),
            initial_levels: vec![Levels { person: 0.2, agent: 0.7 }, Levels { person: 0.9, agent: 0.1 }],
            started_at_ms: 1_000_000u64,
            budget_ms: 900u64,
            clock_ms: 1_214_000u64,
            paused: true,
        }
    }
}

fn no_transcript_app() -> Element {
    rsx! {
        LiveVoiceCallCard {
            agent: relay(),
            person_name: "Dana",
            phase: CallPhase::Speaking,
            turns: call_turns(),
            started_at_ms: 1_000_000u64,
            budget_ms: 1_500u64,
            clock_ms: 1_214_000u64,
            show_transcript: false,
        }
    }
}

fn empty_app() -> Element {
    rsx! {
        LiveVoiceCallCard {
            agent: relay(),
            person_name: "Dana",
            phase: CallPhase::Listening,
            started_at_ms: 1_000_000u64,
            budget_ms: 900u64,
            clock_ms: 1_030_000u64,
        }
    }
}

fn menu_app() -> Element {
    rsx! {
        LiveVoiceCallCard {
            agent: relay(),
            person_name: "Dana",
            phase: CallPhase::Listening,
            started_at_ms: 1_000_000u64,
            budget_ms: 900u64,
            clock_ms: 1_030_000u64,
            settings: vec![SettingsSection {
                title: Some("Voice".into()),
                items: vec![
                    SettingsItem {
                        id: "captions".into(),
                        label: "Show captions".into(),
                        icon: None,
                        checked: Some(true),
                        on_select: None,
                    },
                    SettingsItem {
                        id: "end".into(),
                        label: "End call".into(),
                        icon: None,
                        checked: None,
                        on_select: None,
                    },
                ],
            }],
        }
    }
}

#[test]
fn clock_reads_minutes_and_hours() {
    assert_eq!(format_clock(0), "0:00");
    assert_eq!(format_clock(214_000), "3:34");
    assert_eq!(format_clock(3_725_000), "1:02:05");
}

#[test]
fn median_of_turns_takes_the_middle_and_floors_an_even_mean() {
    assert_eq!(median(&[]), None);
    assert_eq!(median(&[5]), Some(5));
    assert_eq!(median(&[1180, 640]), Some(910));
    assert_eq!(median(&[3, 1, 2]), Some(2));
}

#[test]
fn budget_verdict_reports_over_and_under_by_the_difference() {
    assert_eq!(budget_verdict(1180, 900), Budget::Over(280));
    assert_eq!(budget_verdict(900, 900), Budget::Under(0));
    assert_eq!(budget_verdict(800, 900), Budget::Under(100));
    assert_eq!(verdict_text(1180, 900), "over budget by 280 ms");
    assert_eq!(verdict_text(640, 900), "under budget by 260 ms");
}

#[test]
fn headline_label_states_total_and_budget_in_words() {
    assert_eq!(
        headline_label(Some(1180), 900),
        "Voice to voice: 1,180 ms, over budget by 280 ms"
    );
    assert_eq!(headline_label(None, 900), "Voice to voice: no response yet");
}

#[test]
fn count_up_starts_at_zero_and_lands_on_the_target() {
    assert_eq!(count_value(1180, 0), 0);
    assert_eq!(count_value(1180, u32::MAX), 1180);
    let mut previous = 0;
    for frame in 0..=40 {
        let value = count_value(1180, frame);
        assert!(value >= previous, "count-up never falls");
        previous = value;
    }
}

#[test]
fn latest_response_is_the_newest_agent_turn_and_sums_stages_when_unset() {
    let mut turns = call_turns();
    assert_eq!(latest_response(&turns), Some(1180));
    turns.push(Turn {
        id: "t5".into(),
        speaker: Speaker::Agent,
        text: "Yes, it drops off in two days.".into(),
        spoken: None,
        interrupted: false,
        response_ms: None,
        latency: Some(latency(100, 100, 100, 100, 100)),
    });
    assert_eq!(latest_response(&turns), Some(500));
    assert_eq!(response_of(&turns[0]), Some(640));
}

#[test]
fn latency_total_is_the_sum_of_its_five_stages() {
    let stages = latency(210, 240, 390, 170, 170);
    assert_eq!(stages.total(), 1180);
    assert_eq!(stages.stages(), [210, 240, 390, 170, 170]);
    assert_eq!(Stage::Model.label(), "Model");
}

#[test]
fn share_rounds_to_a_whole_percent_of_the_wait() {
    assert_eq!(share_percent(220, 630), 35);
    assert_eq!(share_percent(10, 0), 0);
}

#[test]
fn stage_spans_tile_the_bar_up_to_the_response_time() {
    let spans = stage_spans([210, 240, 390, 170, 170], 1180);
    let (last_start, last_width) = spans[4];
    assert!((last_start + last_width - 100.0).abs() < 1e-9);
    assert!((spans[1].0 - 210.0 / 1180.0 * 100.0).abs() < 1e-9);
}

#[test]
fn word_progress_counts_only_what_was_spoken_before_an_interruption() {
    let mut turn = Turn::agent("a", "one two three four", 500, latency(0, 0, 0, 0, 500));
    assert_eq!(word_progress(&turn), (4, 4));
    turn.spoken = Some(2);
    assert_eq!(word_progress(&turn), (2, 4));
    turn.interrupted = true;
    turn.spoken = None;
    assert_eq!(word_progress(&turn), (0, 4));
}

#[test]
fn announcement_speaks_the_newest_ended_turn_only() {
    let mut turns = call_turns();
    turns.push(Turn::agent(
        "t5",
        "Relay will check the second charge now.",
        700,
        latency(0, 0, 0, 0, 700),
    ));
    turns.last_mut().unwrap().spoken = Some(2);
    let heard = announcement(&turns, "Relay", "Dana").unwrap();
    assert_eq!(
        heard,
        "Dana: Will the duplicate drop off my card by itself?"
    );

    turns.last_mut().unwrap().spoken = None;
    assert_eq!(
        announcement(&turns, "Relay", "Dana").unwrap(),
        "Relay: Relay will check the second charge now."
    );

    turns.last_mut().unwrap().interrupted = true;
    assert_eq!(
        announcement(&turns, "Relay", "Dana").unwrap(),
        "Relay, interrupted: Relay will check the second charge now."
    );
}

#[test]
fn lanes_keep_the_newest_bars_and_clamp_levels() {
    let mut lane = Vec::new();
    for seq in 0..(LANE_BARS as u64 + 5) {
        push_sample(
            &mut lane,
            seq,
            Levels {
                person: 0.5,
                agent: 0.0,
            },
        );
    }
    assert_eq!(lane.len(), LANE_BARS);
    assert_eq!(lane[0].0, 5);

    push_sample(
        &mut lane,
        999,
        Levels {
            person: 1.7,
            agent: f64::NAN,
        },
    );
    let newest = lane.last().unwrap().1;
    assert_eq!(newest.person, 1.0);
    assert_eq!(newest.agent, 0.0);
    assert_eq!(bar_percent(0.0), 3.0);
}

#[test]
fn checked_items_follow_the_viewer_override() {
    let item = SettingsItem {
        id: "captions".into(),
        label: "Show captions".into(),
        icon: None,
        checked: Some(true),
        on_select: None,
    };
    let none = BTreeMap::new();
    assert_eq!(checked_now(&item, &none), Some(true));
    let toggled = BTreeMap::from([("captions".to_string(), false)]);
    assert_eq!(checked_now(&item, &toggled), Some(false));
    let plain = SettingsItem {
        checked: None,
        ..item
    };
    assert_eq!(checked_now(&plain, &toggled), None);
}

#[test]
fn clock_stops_while_connecting_or_paused() {
    assert!(!CallPhase::Connecting.is_running(false));
    assert!(!CallPhase::Ended.is_running(false));
    assert!(!CallPhase::Listening.is_running(true));
    assert!(CallPhase::Speaking.is_running(false));
    assert!(!CallPhase::Connecting.can_control());
    assert!(CallPhase::Thinking.can_control());
}

#[test]
fn listening_card_shows_badge_lanes_latency_and_footer() {
    let html = render(listening_app);
    assert!(html.contains("Dana"));
    assert!(html.contains("Invoice question"));
    assert!(html.contains("Listening"));
    assert!(html.contains("kit-lvc__latency"));
    assert_eq!(count(&html, "class=\"kit-lvc__seg\""), 5);
    assert!(html.contains("over budget by 280 ms"));
    assert!(html.contains("2 agent turns"));
    assert!(html.contains("median 910 ms"));
    assert!(html.contains("aria-pressed=\"false\""));
    assert!(!html.contains("kit-lvc__lane--shimmer"));
}

#[test]
fn thinking_card_shimmers_the_agent_lane_and_counts_from_zero() {
    let html = render(thinking_app);
    assert!(html.contains("kit-lvc__lane--shimmer"));
    assert!(html.contains("kit-lvc__figure\">0<"));
    assert!(html.contains("data-phase=\"thinking\""));
}

#[test]
fn connecting_card_has_no_clock_and_disabled_controls() {
    let html = render(connecting_app);
    assert!(html.contains("Not started"));
    assert!(!html.contains("kit-lvc__latency"));
    assert!(html.contains("median –"));
    assert_eq!(count(&html, "disabled"), 2);
}

#[test]
fn ended_and_paused_card_holds_its_lanes_and_reports_pressed_pause() {
    let html = render(ended_paused_app);
    assert!(html.contains("data-phase=\"ended\""));
    assert!(html.contains("aria-pressed=\"true\""));
    assert_eq!(count(&html, "disabled"), 2);
    assert_eq!(count(&html, "class=\"kit-lvc__bar\""), 4);
}

#[test]
fn transcript_line_is_omitted_when_show_transcript_is_false() {
    let html = render(no_transcript_app);
    assert!(!html.contains("kit-lvc__line"));
    assert!(html.contains("kit-lvc__latency"));
    assert!(html.contains("kit-lvc__foot"));
}

#[test]
fn no_turns_shows_dashes_and_omits_transcript_and_latency() {
    let html = render(empty_app);
    assert!(html.contains("kit-lvc__figure\">–<"));
    assert!(html.contains("median –"));
    assert!(!html.contains("kit-lvc__line"));
    assert!(!html.contains("kit-lvc__latency"));
}

#[test]
fn settings_trigger_is_a_collapsed_menu_button_while_the_menu_is_closed() {
    let html = render(menu_app);
    assert!(html.contains("aria-haspopup=\"menu\""));
    assert!(html.contains("aria-expanded=\"false\""));
    assert!(!html.contains("role=\"menu\""));
}

#[test]
fn stage_names_are_the_five_in_order() {
    let names: Vec<&str> = Stage::ALL.iter().map(|s| s.label()).collect();
    assert_eq!(
        names,
        ["Endpoint", "Transcribe", "Model", "Voice", "Network"]
    );
}

#[test]
fn toggling_a_checkable_item_flips_the_mark_read_by_its_item_id() {
    let item = SettingsItem {
        id: "captions".into(),
        label: "Show captions".into(),
        icon: None,
        checked: Some(true),
        on_select: None,
    };
    let mut overrides = BTreeMap::new();
    toggle_checked(&item, &mut overrides);
    assert_eq!(checked_now(&item, &overrides), Some(false));
    toggle_checked(&item, &mut overrides);
    assert_eq!(checked_now(&item, &overrides), Some(true));
    let plain = SettingsItem {
        checked: None,
        ..item
    };
    toggle_checked(&plain, &mut overrides);
    assert_eq!(checked_now(&plain, &overrides), None);
}
