use dioxus::prelude::*;
use rv2_kit::components::token_readiness_net::{AutoRun, Place, TokenReadinessNet, Transition};

use crate::kit::Item;

/// A release plan: schema work fans out to a client brief and a changelog, both feed a review path, and a
/// release lead approves the last step.
#[component]
pub fn TokenReadinessNetDemo() -> Element {
    let mut last = use_signal(String::new);
    rsx! {
        Item { slug: "token-readiness-net", name: "TokenReadinessNet",
            TokenReadinessNet {
                run_name: "Launch 3.1",
                places: demo_places(),
                transitions: demo_transitions(),
                auto_run: demo_auto_run(),
                loop_run: true,
                on_fire: move |id: String| last.set(format!("fired {id}")),
            }
            div { class: "gl-out", "data-out": "token-readiness-net", "{last()}" }
        }
    }
}

fn demo_places() -> Vec<Place> {
    vec![
        Place::new("schema", "Schema ready", 0.0, 1.0).with_tokens(2),
        Place::new("brief", "Client brief", 2.0, 0.0),
        Place::new("tests", "Tests green", 4.0, 0.0),
        Place::new("docs", "Docs written", 2.0, 2.0),
        Place::new("copy", "Copy approved", 4.0, 2.0),
        Place::new("live", "Live", 6.0, 1.0).end(),
    ]
}

fn demo_transitions() -> Vec<Transition> {
    vec![
        Transition::new("migrate", "Migrate schema", 1.0, 0.0)
            .takes(&["schema"])
            .gives(&["brief"])
            .by_agent("data", "Data agent", None),
        Transition::new("update", "Update client", 3.0, 0.0)
            .takes(&["brief"])
            .gives(&["tests"])
            .by_agent("client", "Client agent", None),
        Transition::new("changelog", "Draft changelog", 1.0, 2.0)
            .takes(&["schema"])
            .gives(&["docs"])
            .by_agent("docs", "Docs agent", None),
        Transition::new("review", "Review copy", 3.0, 2.0)
            .takes(&["docs"])
            .gives(&["copy"])
            .by_agent("editor", "Editor agent", None),
        Transition::new("ship", "Ship to live", 5.0, 1.0)
            .takes(&["tests", "copy"])
            .gives(&["live"])
            .by_person("Release lead", None),
    ]
}

fn demo_auto_run() -> Vec<AutoRun> {
    ["migrate", "changelog", "update", "review", "ship"]
        .into_iter()
        .map(|id| AutoRun::One(id.to_string()))
        .collect()
}
