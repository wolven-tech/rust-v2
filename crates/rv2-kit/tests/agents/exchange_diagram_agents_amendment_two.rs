use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::agents::exchange_diagram::{
    Actor, ActorRole, Exchange, ExchangeDiagram, ExchangeKind, ExchangeState,
};

const DIAGRAM_CSS: &str = include_str!("../../assets/exchange-diagram.css");

fn cast() -> Vec<Actor> {
    let agent = |key: &str, caption: &str| Actor {
        actor_key: key.to_string(),
        role: ActorRole::Agent,
        caption: caption.to_string(),
        mark_source: None,
        tint_key: None,
        model_tag: None,
        summary: None,
    };
    vec![
        Actor {
            actor_key: "p".to_string(),
            role: ActorRole::Person,
            caption: "You".to_string(),
            mark_source: None,
            tint_key: None,
            model_tag: None,
            summary: None,
        },
        agent("a", "Planner"),
        agent("t", "Researcher"),
        agent("w", "Writer"),
        agent("r", "Reviewer"),
    ]
}

fn exchange(
    key: &str,
    from: &str,
    to: &str,
    kind: ExchangeKind,
    state: ExchangeState,
    headline: &str,
) -> Exchange {
    Exchange {
        exchange_key: key.to_string(),
        from_key: from.to_string(),
        to_key: to.to_string(),
        kind,
        answers_key: None,
        state,
        sent_at_ms: None,
        group_tag: None,
        headline: headline.to_string(),
        detail_text: None,
    }
}

/// Instance one: an open request from You to Planner, and Planner's self-addressed exchange.
fn diagram_at_rest() -> Vec<Exchange> {
    vec![
        exchange(
            "e1",
            "p",
            "a",
            ExchangeKind::Request,
            ExchangeState::Ok,
            "Plan the release notes",
        ),
        exchange(
            "e2",
            "a",
            "a",
            ExchangeKind::Answer,
            ExchangeState::Ok,
            "Scope noted",
        ),
    ]
}

/// Instance two: the first two rows as at rest, then a failed request, a request
/// awaiting the person, and the answer that closes e1.
fn diagram_branched() -> Vec<Exchange> {
    let mut answer = exchange(
        "e5",
        "a",
        "p",
        ExchangeKind::Answer,
        ExchangeState::Ok,
        "Plan ready, four steps",
    );
    answer.answers_key = Some("e1".to_string());
    vec![
        exchange(
            "e1",
            "p",
            "a",
            ExchangeKind::Request,
            ExchangeState::Ok,
            "Plan the release notes",
        ),
        exchange(
            "e2",
            "a",
            "a",
            ExchangeKind::Answer,
            ExchangeState::Ok,
            "Scope noted",
        ),
        exchange(
            "e3",
            "a",
            "r",
            ExchangeKind::Request,
            ExchangeState::Failed,
            "Review the draft",
        ),
        exchange(
            "e4",
            "a",
            "p",
            ExchangeKind::Request,
            ExchangeState::AwaitingPerson,
            "Approve the outline?",
        ),
        answer,
    ]
}

fn row_names(html: &str) -> Vec<String> {
    html.split("aria-label=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .filter(|name| name.contains("Opens a card."))
        .map(str::to_string)
        .collect()
}

#[test]
fn diagram_at_rest_shows_five_chips_and_counts_working_and_messages() {
    let html = render(|| {
        rsx! { ExchangeDiagram { actors: cast(), exchanges: diagram_at_rest(), run_heading: "Release run" } }
    });
    assert_eq!(html.matches("class=\"kit-agsq__chip\"").count(), 5);
    assert_eq!(html.matches("class=\"kit-agsq__life\"").count(), 10);
    assert!(html.contains("1 working · 2 messages"));
}

#[test]
fn request_carries_its_headline_tag_and_open_bar_and_self_loop_is_marked() {
    let html = render(|| {
        rsx! { ExchangeDiagram { actors: cast(), exchanges: diagram_at_rest(), run_heading: "Release run" } }
    });
    assert!(html.contains(">Plan the release notes<"));
    assert_eq!(html.matches("data-state=\"working\"").count(), 1);
    assert_eq!(html.matches("data-self=\"true\"").count(), 1);
}

#[test]
fn arrows_are_not_boxed_and_only_group_frames_draw_a_frame() {
    let html = render(|| {
        rsx! { ExchangeDiagram { actors: cast(), exchanges: diagram_at_rest(), run_heading: "Release run" } }
    });
    assert_eq!(html.matches("kit-agsq__group").count(), 0);
    let row_rule = DIAGRAM_CSS
        .split(".kit-agsq__row {")
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .unwrap_or_default();
    assert!(row_rule.contains("background: none;"));
    assert!(row_rule.contains("border: 0;"));
}

#[test]
fn answer_runs_back_and_failed_and_awaiting_exchanges_say_so_in_words() {
    let html = render(|| {
        rsx! { ExchangeDiagram { actors: cast(), exchanges: diagram_branched(), run_heading: "Release run" } }
    });
    assert!(html.contains("data-direction=\"backward\""));
    assert!(html.contains("Planner to Reviewer, Review the draft, Failed. Opens a card."));
    assert_eq!(html.matches("kit-agsq__cross").count(), 1);
    assert!(html.contains("Needs your reply"));
    assert!(html.contains("data-state=\"awaiting-person\""));
}

#[test]
fn rows_of_the_first_diagram_keep_their_places_in_the_second() {
    let first = render(|| {
        rsx! { ExchangeDiagram { actors: cast(), exchanges: diagram_at_rest(), run_heading: "Release run" } }
    });
    let second = render(|| {
        rsx! { ExchangeDiagram { actors: cast(), exchanges: diagram_branched(), run_heading: "Release run" } }
    });
    let first_rows = row_names(&first);
    let second_rows = row_names(&second);
    assert_eq!(first_rows.len(), 2);
    assert_eq!(second_rows.len(), 5);
    assert_eq!(second_rows[..2], first_rows[..]);
}
