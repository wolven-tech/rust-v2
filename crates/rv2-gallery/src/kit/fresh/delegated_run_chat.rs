use dioxus::prelude::*;

use rv2_kit::screens::delegated_run_chat::{
    Agent, Answer, Block, BlockTone, Chat, DelegatedRunChat, SKIP_ANSWER, Step, StepState,
};

const TICK_MS: u64 = 1400;

fn step(label: &str, state: StepState) -> Step {
    Step {
        label: label.into(),
        state,
    }
}

fn agent(id: &str, role: &str, description: &str, tier: u8, steps: Vec<Step>) -> Agent {
    Agent {
        id: id.into(),
        role: role.into(),
        description: description.into(),
        model_label: "Fast model".into(),
        tier,
        step_list: steps,
    }
}

fn orchestrator() -> Agent {
    agent(
        "lead",
        "Lead",
        "Splits the goal and hands out the work",
        0,
        Vec::new(),
    )
}

/// The team at one point of the sample run. `stage` runs 0 (idle) to 4 (complete).
fn team_at(stage: u8) -> Vec<Agent> {
    let research = match stage {
        0 => Vec::new(),
        1 => vec![
            step("Pull the filings", StepState::Done),
            step("Check the claims", StepState::Working),
        ],
        2 | 3 => vec![
            step("Pull the filings", StepState::Done),
            step("Check the claims", StepState::Working),
        ],
        _ => vec![
            step("Pull the filings", StepState::Done),
            step("Check the claims", StepState::Done),
        ],
    };
    let drafting = match stage {
        0 => Vec::new(),
        1 => vec![step("Outline the memo", StepState::Waiting)],
        2 => vec![step("Outline the memo", StepState::Working)],
        3 => vec![
            step("Outline the memo", StepState::Done),
            step("Write the summary", StepState::Working),
        ],
        _ => vec![
            step("Outline the memo", StepState::Done),
            step("Write the summary", StepState::Done),
        ],
    };
    let checks = match stage {
        0 | 1 => vec![step("Verify the totals", StepState::Waiting)],
        2 => vec![step("Verify the totals", StepState::Waiting)],
        3 => vec![step("Verify the totals", StepState::Working)],
        _ => vec![step("Verify the totals", StepState::Done)],
    };
    vec![
        agent(
            "research",
            "Research",
            "Reads the filings and checks each figure",
            1,
            research,
        ),
        agent(
            "drafting",
            "Drafting",
            "Turns the findings into a memo",
            1,
            drafting,
        ),
        agent(
            "checks",
            "Checks",
            "Re-verifies totals before anything leaves",
            2,
            checks,
        ),
    ]
}

fn link_block() -> Block {
    Block {
        id: "link-account".into(),
        agent_id: "research".into(),
        tone: BlockTone::Wait,
        message: "The filings portal needs the account linked before it can fetch the 2024 forms."
            .into(),
        waiting_for: "account link".into(),
        answer_list: vec![
            Answer {
                id: "link".into(),
                full_label: "Link the account".into(),
                short_label: "Link".into(),
            },
            Answer {
                id: SKIP_ANSWER.into(),
                full_label: "Skip this step".into(),
                short_label: "Skip".into(),
            },
        ],
    }
}

fn blocks_at(stage: u8) -> Vec<Block> {
    if stage == 2 {
        vec![link_block()]
    } else {
        Vec::new()
    }
}

fn reply_at(stage: u8) -> String {
    match stage {
        0 => String::new(),
        1 => "On it. Research is reading the filings, drafting is outlining, and checks will verify the totals last.".into(),
        2 => "Research needs the portal account before it can fetch the forms. Everything else is moving.".into(),
        _ => "The memo is ready and every total has been checked against the filings.".into(),
    }
}

fn chats() -> Vec<Chat> {
    vec![
        Chat {
            id: "filings".into(),
            title: "Filing review".into(),
        },
        Chat {
            id: "pricing".into(),
            title: "Pricing notes".into(),
        },
    ]
}

async fn pause(ms: u64) {
    let _ = document::eval(&format!(
        "await new Promise((resolve) => setTimeout(resolve, {ms})); return true;"
    ))
    .await;
}

/// A sample run: send a goal and the team works through it, stopping at a block that
/// asks for the portal account. Answering it resumes the run.
#[component]
pub fn DelegatedRunChatDemo() -> Element {
    let mut stage = use_signal(|| 0u8);
    let mut empty = use_signal(|| true);

    rsx! {
        div { style: "height: 680px; max-width: 1100px;",
            DelegatedRunChat {
                prompt: "",
                on_prompt: move |_text: String| {
                    empty.set(false);
                    stage.set(1);
                    spawn(async move {
                        pause(TICK_MS).await;
                        stage.set(2);
                    });
                },
                on_resolve: move |(_agent, _block, _answer): (String, String, String)| {
                    stage.set(3);
                    spawn(async move {
                        pause(TICK_MS).await;
                        stage.set(4);
                    });
                },
                on_navigate: move |_label: String| {},
                on_mode_change: move |_mode: String| {},
                chats: chats(),
                section_list: vec!["Runs".to_string(), "Agents".to_string(), "Connections".to_string()],
                empty: empty(),
                orchestrator: orchestrator(),
                agents: team_at(stage()),
                blocks: blocks_at(stage()),
                reply: reply_at(stage()),
            }
        }
    }
}
