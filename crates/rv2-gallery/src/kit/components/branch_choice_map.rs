use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn BranchChoiceMapDemo() -> Element {
    use rv2_kit::components::branch_choice_map::{
        Branch, BranchChoiceMap, Consequence, FollowUp, Fork, Risk, Selection,
    };
    let mut last = use_signal(String::new);
    let plain = |text: &str| Consequence {
        text: text.into(),
        flag_explanation: None,
        reference_url: None,
    };
    let flagged = |text: &str, note: &str| Consequence {
        text: text.into(),
        flag_explanation: Some(note.into()),
        reference_url: None,
    };
    let branch = |label: &str, consequences: Vec<Consequence>, preferred: bool| Branch {
        branch_label: label.into(),
        branch_mark: None,
        consequences,
        touched_apps: vec!["Billing DB".into()],
        agent_preferred: preferred,
        follow_up: None,
    };
    let option = |label: &str| branch(label, vec![], false);
    let migration = Fork {
        fork_id: "f1".into(),
        question_text:
            "Apply the schema change to the live table now, or after the replica catches up?".into(),
        context_text: Some("The table holds 4.2M rows and checkout writes to it.".into()),
        agent_name: "Migration agent".into(),
        model_name: Some("model A".into()),
        agent_mark: None,
        risk_level: Some(Risk::High),
        branches: vec![
            Branch {
                follow_up: Some(FollowUp {
                    question_text: "Notify the owner first?".into(),
                    branches: vec![option("Notify now"), option("Notify after cutover")],
                }),
                ..branch(
                    "Apply now",
                    vec![
                        flagged(
                            "Table locks for about 40 seconds",
                            "Checkout writes queue behind the lock and retry up to three times.",
                        ),
                        plain("Replica falls behind for the rest of the window"),
                    ],
                    false,
                )
            },
            Branch {
                follow_up: Some(FollowUp {
                    question_text: "Run the backfill in the same window?".into(),
                    branches: vec![option("Backfill tonight"), option("Backfill next week")],
                }),
                ..branch(
                    "Wait for replica",
                    vec![
                        plain("Migration finishes once the replica catches up"),
                        plain("No write-path impact"),
                    ],
                    true,
                )
            },
            branch(
                "Stop and report",
                vec![
                    plain("No schema change is made"),
                    plain("Owner gets a summary of the blocker"),
                ],
                false,
            ),
        ],
    };
    let pricing = Fork {
        fork_id: "f2".into(),
        question_text: "Publish the price change to all plans?".into(),
        context_text: Some("Affects 2,300 active subscriptions.".into()),
        agent_name: "Pricing agent".into(),
        model_name: Some("model B".into()),
        agent_mark: None,
        risk_level: Some(Risk::High),
        branches: vec![
            option("Publish now"),
            option("Stage for Monday"),
            option("Hold"),
        ],
    };
    rsx! {
        Item { slug: "branch-choice-map", name: "BranchChoiceMap",
            BranchChoiceMap {
                pending_forks: vec![migration.clone(), pricing],
                heading_text: "Decisions",
                allow_custom: true,
                on_select: Callback::new(move |(fork, selection): (Fork, Selection)| {
                    let picked = match selection {
                        Selection::Branch { branch, .. } => branch.branch_label,
                        Selection::Custom { custom_text } => custom_text,
                    };
                    last.set(format!("{}: {picked}", fork.fork_id));
                    None
                }),
            }
            div { class: "gl-out", "data-out": "branch-choice-map", "{last()}" }
        }
        Item { slug: "branch-choice-map-follow-up", name: "BranchChoiceMap",
            BranchChoiceMap {
                pending_forks: vec![migration],
                heading_text: "Decisions",
                allow_custom: true,
                initial_pick: Some(0),
            }
        }
    }
}
