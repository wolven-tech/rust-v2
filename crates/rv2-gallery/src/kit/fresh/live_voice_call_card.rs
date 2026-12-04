use dioxus::prelude::*;
use rv2_kit::components::live_voice_call_card::{
    Agent, CallPhase, Latency, Levels, LiveVoiceCallCard, SettingsItem, SettingsSection, Turn,
};

use crate::kit::{Item, gallery_now};

/// Stages of the latest answer; they sum to its 1,180 ms response time.
const LATEST: Latency = Latency {
    endpoint: 210,
    transcribe: 240,
    model: 390,
    voice: 170,
    network: 170,
};

/// Five turns, oldest first. The newest is the person's, so the call is listening.
fn demo_turns() -> Vec<Turn> {
    vec![
        Turn::person("d1", "Hi, I have a question about invoice 2291."),
        Turn::agent(
            "d2",
            "Hi Dana, this is Relay. I can look at that invoice with you.",
            640,
            Latency {
                endpoint: 120,
                transcribe: 150,
                model: 240,
                voice: 80,
                network: 50,
            },
        ),
        Turn::person("d3", "It shows two charges on the same day."),
        Turn::agent(
            "d4",
            "I see both. The second is a retry of a payment that timed out, and it is still pending.",
            1180,
            LATEST,
        ),
        Turn::person(
            "d5",
            "So the duplicate will drop off my card by itself, right?",
        ),
    ]
}

/// A filled lane history, so the lanes read as a call in progress at rest.
fn demo_history() -> Vec<Levels> {
    (0..32)
        .map(|i| {
            let wave = ((i * 7) % 11) as f64 / 11.0;
            Levels {
                person: 0.15 + wave * 0.7,
                agent: 0.0,
            }
        })
        .collect()
}

fn demo_settings(mut last: Signal<String>) -> Vec<SettingsSection> {
    vec![
        SettingsSection {
            title: Some("Voice".to_string()),
            items: vec![
                SettingsItem {
                    id: "captions".into(),
                    label: "Show captions".into(),
                    icon: None,
                    checked: Some(true),
                    on_select: Some(EventHandler::new(move |_| {
                        last.set("Captions toggled".to_string())
                    })),
                },
                SettingsItem {
                    id: "quiet".into(),
                    label: "Quiet mode".into(),
                    icon: None,
                    checked: Some(false),
                    on_select: Some(EventHandler::new(move |_| {
                        last.set("Quiet mode toggled".to_string())
                    })),
                },
            ],
        },
        SettingsSection {
            title: None,
            items: vec![SettingsItem {
                id: "end".into(),
                label: "End call".into(),
                icon: None,
                checked: None,
                on_select: Some(EventHandler::new(move |_| {
                    last.set("End call chosen".to_string())
                })),
            }],
        },
    ]
}

#[component]
pub fn LiveVoiceCallCardDemo() -> Element {
    let now = gallery_now();
    let mut paused = use_signal(|| false);
    let mut last = use_signal(String::new);
    let last_action = last();
    rsx! {
        Item { slug: "live-voice-call-card", name: "Live voice call card",
            LiveVoiceCallCard {
                agent: Agent {
                    id: "relay-support".to_string(),
                    name: "Relay".to_string(),
                    color: Some(3),
                },
                subtitle: Some("Invoice question".to_string()),
                person_name: "Dana",
                phase: CallPhase::Listening,
                turns: demo_turns(),
                levels: Levels { person: 0.45, agent: 0.0 },
                initial_levels: demo_history(),
                started_at_ms: now.saturating_sub(214_000),
                budget_ms: 900u64,
                clock_ms: Some(now),
                paused: paused(),
                on_pause_change: move |next: bool| paused.set(next),
                on_barge_in: move |_| last.set("Interrupted Relay".to_string()),
                settings: demo_settings(last),
            }
            p { "Last action: {last_action}" }
        }
    }
}
