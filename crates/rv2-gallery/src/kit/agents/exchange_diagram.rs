use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn ExchangeDiagramDemo() -> Element {
    use rv2_kit::agents::exchange_diagram::{
        Actor, ActorRole, Exchange, ExchangeDiagram, ExchangeKind, ExchangeState,
    };
    let mut last = use_signal(String::new);
    let actors = vec![
        Actor {
            actor_key: "p".into(),
            role: ActorRole::Person,
            caption: "You".into(),
            mark_source: None,
            tint_key: None,
            model_tag: None,
            summary: None,
        },
        Actor {
            actor_key: "a".into(),
            role: ActorRole::Agent,
            caption: "Planner".into(),
            mark_source: None,
            tint_key: None,
            model_tag: Some("Large model".into()),
            summary: Some("Breaks the release into steps and routes each one.".into()),
        },
        Actor {
            actor_key: "t".into(),
            role: ActorRole::Agent,
            caption: "Researcher".into(),
            mark_source: None,
            tint_key: None,
            model_tag: Some("Small model".into()),
            summary: Some("Reads commits since the last tag.".into()),
        },
        Actor {
            actor_key: "w".into(),
            role: ActorRole::Agent,
            caption: "Writer".into(),
            mark_source: None,
            tint_key: None,
            model_tag: Some("Small model".into()),
            summary: Some("Drafts the highlights from the grouped commits.".into()),
        },
        Actor {
            actor_key: "r".into(),
            role: ActorRole::Agent,
            caption: "Reviewer".into(),
            mark_source: None,
            tint_key: None,
            model_tag: Some("Large model".into()),
            summary: Some("Checks the draft against the changelog.".into()),
        },
    ];
    let ex = |key: &str,
              from: &str,
              to: &str,
              kind: ExchangeKind,
              state: ExchangeState,
              headline: &str| Exchange {
        exchange_key: key.into(),
        from_key: from.into(),
        to_key: to.into(),
        kind,
        answers_key: None,
        state,
        sent_at_ms: key[1..].parse::<i64>().ok().map(|n| n * 20_000),
        group_tag: None,
        headline: headline.into(),
        detail_text: None,
    };
    let plan = ex(
        "e1",
        "p",
        "a",
        ExchangeKind::Request,
        ExchangeState::Ok,
        "Plan the release notes",
    );
    let scope = ex(
        "e2",
        "a",
        "a",
        ExchangeKind::Answer,
        ExchangeState::Ok,
        "Scope noted",
    );
    let at_rest = vec![plan.clone(), scope.clone()];
    let mut plan_answer = ex(
        "e5",
        "a",
        "p",
        ExchangeKind::Answer,
        ExchangeState::Ok,
        "Plan ready, four steps",
    );
    plan_answer.answers_key = Some("e1".into());
    let branched = vec![
        plan,
        scope,
        ex(
            "e3",
            "a",
            "r",
            ExchangeKind::Request,
            ExchangeState::Failed,
            "Review the draft",
        ),
        ex(
            "e4",
            "a",
            "p",
            ExchangeKind::Request,
            ExchangeState::AwaitingPerson,
            "Approve the outline?",
        ),
        plan_answer,
    ];
    rsx! {
        Item { slug: "exchange-diagram", name: "ExchangeDiagram",
            ExchangeDiagram {
                actors: actors.clone(),
                exchanges: at_rest,
                run_heading: "Release run",
                on_pick: move |e: Option<Exchange>| last.set(format!("pick {}", e.map(|x| x.exchange_key).unwrap_or("none".into()))),
            }
            div { class: "gl-out", "data-out": "exchange-diagram", "{last()}" }
        }
        Item { slug: "exchange-diagram-branched", name: "ExchangeDiagram",
            ExchangeDiagram {
                actors,
                exchanges: branched,
                run_heading: "Release run, with a failed review",
            }
        }
    }
}
