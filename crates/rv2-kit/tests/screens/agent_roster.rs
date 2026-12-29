use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::agent_roster::{
    AgentRoster, Provider, RosterEntry, RosterView, RunState, form_ready, name_mark,
    paused_after_request, summary_text,
};

#[test]
fn roster_counts_and_summary_follow_run_states() {
    assert_eq!(summary_text(&[]), "0 working · 0 idle · 0 paused");
    assert_eq!(
        paused_after_request(RunState::Working, true),
        RunState::Paused
    );
    assert_eq!(
        paused_after_request(RunState::Paused, false),
        RunState::Idle
    );
    assert_eq!(name_mark("ada"), "A");
    assert_eq!(name_mark(""), "?");
    assert!(!form_ready("   "));
}

#[test]
fn roster_empty_shows_only_the_note_and_new_agent() {
    let html = render(roster_empty_app);
    assert!(html.contains("No agents yet"));
    assert!(!html.contains("kit-ro__cards"));
}

fn roster_empty_app() -> Element {
    rsx! { AgentRoster { is_empty: true } }
}

fn entry(id: &str, name: &str, state: RunState) -> RosterEntry {
    RosterEntry {
        id: id.into(),
        display_name: name.into(),
        role_label: "Reviews the design".into(),
        identity_hue_token: None,
        model_name: "Model X".into(),
        model_provider: Provider::Anthropic,
        run_state: state,
        current_activity: (state == RunState::Working).then(|| "Reading the spec".to_string()),
        last_run_label: None,
        runs_this_week: 7,
        cost_this_week: Some(2.5),
        daily_run_counts: Vec::new(),
        owner_name: None,
        instruction_text: None,
        skill_names: Vec::new(),
        app_refs: Vec::new(),
        recent_tasks: Vec::new(),
    }
}

fn compact_app() -> Element {
    rsx! {
        AgentRoster {
            roster_entries: vec![
                entry("rev", "Reviewer", RunState::Idle),
                entry("bld", "Builder", RunState::Working),
            ],
            initial_view: RosterView::Compact,
            read_only: true,
        }
    }
}

#[test]
fn the_compact_layout_shows_no_model_runs_cost_or_idle_badge() {
    let html = render(compact_app);
    assert!(html.contains("data-view=\"compact\""), "{html}");
    assert!(html.contains("Reviewer") && html.contains("Reviews the design"));
    assert!(html.contains("Reading the spec"), "the activity is missing");
    for gone in ["Model X", "7 runs", "$2.50", "kit-ro__figures"] {
        assert!(!html.contains(gone), "{gone} renders in Compact");
    }
    let badges: Vec<&str> = html
        .split("class=\"kit-ro__badge\" data-state=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect();
    assert_eq!(badges, ["working"], "{html}");
}

fn bare_app() -> Element {
    rsx! {
        AgentRoster {
            roster_entries: vec![entry("rev", "Reviewer", RunState::Idle)],
            read_only: true,
            bare: true,
        }
    }
}

#[test]
fn bare_drops_the_heading_layout_toggle_and_spoken_summary() {
    let html = render(bare_app);
    assert!(html.contains("Reviewer"), "{html}");
    for gone in [
        "kit-ro__head",
        "kit-ro__title",
        "kit-ro__summary",
        "Grid layout",
        "0 working · 1 idle",
    ] {
        assert!(!html.contains(gone), "{gone} renders with bare");
    }
}

fn icon(id: String) -> Element {
    // An element list as a host keeps it: a tag plus its attributes, drawn as given.
    let parts: &[(&str, &[(&str, &str)])] = &[
        ("circle", &[("cx", "11"), ("cy", "11"), ("r", "8")]),
        ("path", &[("d", "m21 21-4.3-4.3")]),
    ];
    rsx! {
        svg { class: "host-icon", "data-for": "{id}", view_box: "0 0 24 24",
            for (tag, attributes) in parts.iter() {
                match *tag {
                    "circle" => {
                        let get = |name: &str| attributes.iter().find(|(k, _)| *k == name).map(|(_, v)| *v).unwrap_or_default();
                        rsx! { circle { cx: get("cx"), cy: get("cy"), r: get("r") } }
                    }
                    _ => {
                        let d = attributes.iter().find(|(k, _)| *k == "d").map(|(_, v)| *v).unwrap_or_default();
                        rsx! { path { d } }
                    }
                }
            }
        }
    }
}

fn icon_app() -> Element {
    rsx! {
        AgentRoster {
            roster_entries: vec![entry("rev", "Reviewer", RunState::Idle)],
            initial_view: RosterView::Compact,
            read_only: true,
            mark_icon: Callback::new(icon),
        }
    }
}

#[test]
fn mark_icon_draws_the_host_element_in_place_of_the_initial() {
    let html = render(icon_app);
    let mark = html
        .split("class=\"kit-ro__mark\"")
        .nth(1)
        .and_then(|rest| rest.split("</span>").next())
        .unwrap_or_default();
    assert!(mark.contains("data-for=\"rev\""), "{mark}");
    assert!(mark.contains("<circle") && mark.contains("<path"), "{mark}");
    assert!(!mark.contains(">R<"), "the initial still renders: {mark}");

    let plain = render(compact_app);
    let mark = plain
        .split("class=\"kit-ro__mark\"")
        .nth(1)
        .and_then(|rest| rest.split("</span>").next())
        .unwrap_or_default();
    assert!(
        mark.ends_with(">R"),
        "without mark_icon the initial renders: {mark}"
    );
}

fn open_panel_app() -> Element {
    rsx! {
        AgentRoster {
            roster_entries: vec![entry("rb", "Research Bot", RunState::Idle)],
            initial_open_id: Some("rb".to_string()),
        }
    }
}

#[test]
fn the_open_panel_mark_shows_the_initial_not_the_full_name() {
    let html = render(open_panel_app);
    let mark = html
        .split("kit-ro__mark--lg")
        .nth(1)
        .and_then(|rest| rest.split("</span>").next())
        .unwrap_or_default();
    assert!(mark.ends_with(">R"), "{mark}");
}

#[test]
fn a_pause_request_clears_once_the_host_state_catches_up() {
    use rv2_kit::screens::agent_roster::{shown_state, waiting_requests};
    let pending = vec![("rev".to_string(), true)];
    let before = [entry("rev", "Reviewer", RunState::Working)];
    assert_eq!(waiting_requests(&pending, &before), pending);
    assert_eq!(shown_state(&before[0], &pending), RunState::Paused);
    let caught_up = [entry("rev", "Reviewer", RunState::Paused)];
    assert!(waiting_requests(&pending, &caught_up).is_empty());
    let resumed = entry("rev", "Reviewer", RunState::Idle);
    assert_eq!(shown_state(&resumed, &[]), RunState::Idle);
    assert!(waiting_requests(&pending, &[]).is_empty());
}
