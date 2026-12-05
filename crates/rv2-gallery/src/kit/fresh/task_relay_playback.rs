use dioxus::prelude::*;

use crate::kit::Item;

#[component]
pub fn TaskRelayPlaybackDemo() -> Element {
    use rv2_kit::components::task_relay_playback::TaskRelayPlayback;
    let mut last = use_signal(String::new);
    let mut scrub = use_signal(|| 0.0_f64);
    let agents = demo_agents();
    let events = demo_events();
    rsx! {
        Item { slug: "task-relay-playback", name: "TaskRelayPlayback",
            TaskRelayPlayback {
                agents: agents.clone(),
                events: events.clone(),
                task: Some("Write a weekly incident summary from the on-call notes".to_string()),
                auto_play: false,
                on_handoff: move |(from, to): (String, String)| last.set(format!("handoff {from} to {to}")),
                on_finish: move |_| last.set("run finished".to_string()),
            }
            div { class: "gl-out", "data-out": "task-relay-playback", "{last()}" }
            label { class: "gl-scrub",
                "Host time"
                input {
                    r#type: "range",
                    min: "0",
                    max: "15000",
                    step: "100",
                    value: "{scrub()}",
                    oninput: move |event: FormEvent| scrub.set(event.value().parse::<f64>().unwrap_or(0.0)),
                }
            }
            TaskRelayPlayback {
                agents: agents,
                events: events,
                time: Some(scrub()),
                title: "Host-driven run",
            }
        }
    }
}

fn demo_agents() -> Vec<rv2_kit::components::task_relay_playback::RelayAgent> {
    use rv2_kit::components::task_relay_playback::RelayAgent;
    let agent = |id: &str, name: &str, role: &str, model: &str, doing: &str| RelayAgent {
        id: id.into(),
        name: name.into(),
        role: Some(role.into()),
        model: Some(model.into()),
        doing: Some(doing.into()),
        color: None,
    };
    let mut checker = agent(
        "checker",
        "Checker",
        "Review",
        "Model D",
        "Checking each claim against its note",
    );
    checker.color = Some("var(--kit-id-5)".into());
    vec![
        agent(
            "intake",
            "Intake",
            "Triage",
            "Model A",
            "Holding the ticket and sorting it",
        ),
        agent(
            "investigator",
            "Investigator",
            "Research",
            "Model B",
            "Reading the on-call notes",
        ),
        agent(
            "drafter",
            "Drafter",
            "Writing",
            "Model C",
            "Writing the weekly summary",
        ),
        checker,
    ]
}

fn demo_events() -> Vec<rv2_kit::components::task_relay_playback::RelayEvent> {
    use rv2_kit::components::task_relay_playback::{RelayEvent, RelayOutcome};
    let step = |at: f64, agent: &str, text: &str, cost: f64| RelayEvent {
        at,
        agent: agent.into(),
        text: text.into(),
        to: None,
        end: None,
        note: None,
        logo: None,
        logo_fill: false,
        cost: Some(cost),
    };
    let handoff = |at: f64, from: &str, to: &str, text: &str, cost: f64| RelayEvent {
        to: Some(to.into()),
        ..step(at, from, text, cost)
    };
    let mut started = step(0.0, "intake", "Run started from the ticketing source", 0.0);
    started.logo = Some(ticket_logo());
    let mut pulled = step(
        4_200.0,
        "investigator",
        "Pulled 14 notes from the on-call log",
        0.086,
    );
    pulled.logo = Some(search_logo());
    let mut grouped = handoff(
        6_400.0,
        "investigator",
        "drafter",
        "Grouped the notes into three incidents",
        0.031,
    );
    grouped.logo = Some(square_logo());
    grouped.logo_fill = true;
    let mut noted = step(
        13_500.0,
        "checker",
        "Checked each claim against its source note",
        0.047,
    );
    noted.note = Some("One figure needed a source link".into());
    let mut approved = step(
        15_000.0,
        "checker",
        "Approved: summary ready to send",
        0.019,
    );
    approved.end = Some(RelayOutcome::Approved);
    vec![
        started,
        step(0.0, "intake", "Parsing the request", 0.004),
        handoff(
            1_800.0,
            "intake",
            "investigator",
            "Classified as a weekly digest; handing to the investigator",
            0.012,
        ),
        pulled,
        grouped,
        step(
            8_200.0,
            "drafter",
            "Drafting the summary from the three incidents",
            0.142,
        ),
        handoff(
            11_800.0,
            "drafter",
            "checker",
            "Summary drafted; handing to the checker",
            0.058,
        ),
        noted,
        approved,
    ]
}

fn ticket_logo() -> Element {
    rsx! {
        svg { view_box: "0 0 16 16", width: "14", height: "14",
            path { d: "M2 4h12v3a1 1 0 0 0 0 2v3H2v-3a1 1 0 0 0 0-2z", fill: "currentColor" }
        }
    }
}

fn search_logo() -> Element {
    rsx! {
        svg { view_box: "0 0 16 16", width: "14", height: "14", fill: "none", stroke: "currentColor", stroke_width: "1.6",
            circle { cx: "7", cy: "7", r: "4.5" }
            path { d: "M10.5 10.5 14 14" }
        }
    }
}

fn square_logo() -> Element {
    rsx! {
        svg { view_box: "0 0 16 16", width: "16", height: "16",
            rect { x: "0", y: "0", width: "16", height: "16", fill: "currentColor" }
        }
    }
}
