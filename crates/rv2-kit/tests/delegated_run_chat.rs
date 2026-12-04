use dioxus::prelude::*;
use rv2_kit::screens::delegated_run_chat::{
    Agent, AgentState, Answer, Block, BlockTone, DelegatedRunChat, RunPhase, SKIP_ANSWER, Step,
    StepState, ZOOM_MAX, ZOOM_MIN, agent_state, can_send, card_label, count_words, first_agent,
    fit_zoom, idle_line, newly_open, progress_text, resume_agent, reveal_prefix, run_phase,
    stage_width, steps_summary, tier_neighbour, tier_rows, zoom_step,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn step(label: &str, state: StepState) -> Step {
    Step {
        label: label.into(),
        state,
    }
}

fn agent(id: &str, role: &str, tier: u8, steps: Vec<Step>) -> Agent {
    Agent {
        id: id.into(),
        role: role.into(),
        description: format!("{role} work"),
        model_label: "Model A".into(),
        tier,
        step_list: steps,
    }
}

fn orchestrator() -> Agent {
    agent("orch", "Orchestrator", 0, vec![])
}

fn account_block() -> Block {
    Block {
        id: "b1".into(),
        agent_id: "research".into(),
        tone: BlockTone::Wait,
        message: "The account is not linked yet.".into(),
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

fn team() -> Vec<Agent> {
    vec![
        agent(
            "research",
            "Research",
            1,
            vec![
                step("Read filings", StepState::Done),
                step("Check claims", StepState::Working),
            ],
        ),
        agent(
            "draft",
            "Drafting",
            1,
            vec![step("Outline", StepState::Waiting)],
        ),
        agent(
            "check",
            "Checks",
            2,
            vec![step("Verify", StepState::Waiting)],
        ),
    ]
}

#[test]
fn empty_run_shows_idle_team_offer_and_zero_done() {
    fn app() -> Element {
        rsx! {
            DelegatedRunChat {
                prompt: "",
                on_prompt: move |_: String| {},
                empty: true,
                orchestrator: orchestrator(),
                agents: team(),
            }
        }
    }
    let html = render(app);
    assert!(html.contains("0 of 3 done"));
    assert!(html.contains("Describe the goal."));
    assert!(!html.contains("Needs you"));
    assert!(html.matches("data-state=\"idle\"").count() >= 4);
    assert!(html.contains("Nothing yet"));
}

#[test]
fn open_attention_block_shows_needs_you_tag_and_waiting_card() {
    fn app() -> Element {
        rsx! {
            DelegatedRunChat {
                prompt: "Compare the two filings",
                on_prompt: move |_: String| {},
                orchestrator: orchestrator(),
                agents: team(),
                blocks: vec![account_block()],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("kit-drc__tag"));
    assert!(html.contains("Needs you"));
    assert!(html.contains("Research, needs you, waiting for account link"));
    assert!(html.contains("Answers for Research"));
    assert!(html.contains("Link the account"));
    assert!(html.contains(">Link<"));
}

#[test]
fn loading_run_renders_placeholders_and_no_agent_cards() {
    fn app() -> Element {
        rsx! {
            DelegatedRunChat {
                prompt: "",
                on_prompt: move |_: String| {},
                loading: true,
                orchestrator: orchestrator(),
                agents: team(),
            }
        }
    }
    let html = render(app);
    assert!(html.contains("kit-drc__ph--card"));
    assert!(!html.contains("kit-drc__card\""));
    assert!(html.contains("aria-busy=\"true\""));
}

#[test]
fn complete_run_reads_n_of_n_done_without_tag() {
    fn app() -> Element {
        rsx! {
            DelegatedRunChat {
                prompt: "Done already",
                on_prompt: move |_: String| {},
                orchestrator: orchestrator(),
                agents: vec![agent("a", "Alpha", 1, vec![step("One", StepState::Done)])],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("1/1 done"));
    assert!(!html.contains("Needs you"));
}

#[test]
fn sidebar_starts_folded_and_names_the_workspace() {
    fn app() -> Element {
        rsx! {
            DelegatedRunChat {
                prompt: "",
                on_prompt: move |_: String| {},
                orchestrator: orchestrator(),
            }
        }
    }
    let html = render(app);
    assert!(html.contains("data-folded=\"true\""));
    assert!(html.contains("Harbor Co"));
}

#[test]
fn agent_card_is_named_with_role_state_and_wait_reason() {
    let blocks = [account_block()];
    let research = team()[0].clone();
    let state = agent_state(&research, &blocks);
    assert_eq!(state, AgentState::NeedsYou);
    assert_eq!(
        card_label(&research.role, state, Some("account link")),
        "Research, needs you, waiting for account link"
    );
}

#[test]
fn answer_resumes_the_next_waiting_step() {
    let drafting = team()[1].clone();
    let resumed = resume_agent(&drafting, "link");
    assert_eq!(resumed.step_list[0].state, StepState::Working);
    assert_eq!(agent_state(&resumed, &[]), AgentState::Working);
}

#[test]
fn skip_closes_the_working_step_and_completes_the_agent() {
    let research = team()[0].clone();
    let resumed = resume_agent(&research, SKIP_ANSWER);
    assert_eq!(resumed.step_list[1].state, StepState::Done);
    assert_eq!(agent_state(&resumed, &[]), AgentState::Done);
}

#[test]
fn error_block_reads_failed_and_replaces_attention_wording() {
    let mut block = account_block();
    block.tone = BlockTone::Error;
    let research = team()[0].clone();
    assert_eq!(agent_state(&research, &[block]), AgentState::Failed);
}

#[test]
fn idle_agent_reads_nothing_yet_or_waiting_for_its_turn() {
    let idle = agent("x", "Idle", 1, vec![step("Later", StepState::Waiting)]);
    assert_eq!(agent_state(&idle, &[]), AgentState::Idle);
    assert_eq!(idle_line(&idle), "Waiting for its turn");
    assert_eq!(idle_line(&agent("y", "Empty", 1, vec![])), "Nothing yet");
}

#[test]
fn run_phase_orders_loading_empty_waiting_complete_running() {
    assert_eq!(run_phase(false, true, 1, 0, 2), RunPhase::Loading);
    assert_eq!(run_phase(true, false, 0, 0, 2), RunPhase::Empty);
    assert_eq!(run_phase(false, false, 1, 1, 2), RunPhase::Waiting);
    assert_eq!(run_phase(false, false, 0, 2, 2), RunPhase::Complete);
    assert_eq!(run_phase(false, false, 0, 1, 2), RunPhase::Running);
}

#[test]
fn counter_reads_n_of_m_until_complete() {
    assert_eq!(progress_text(RunPhase::Running, 1, 3), "1 of 3 done");
    assert_eq!(progress_text(RunPhase::Complete, 3, 3), "3/3 done");
}

#[test]
fn tier_order_and_neighbours_stay_within_a_tier() {
    let agents = team();
    assert_eq!(tier_rows(&agents), vec![(1, vec![0, 1]), (2, vec![2])]);
    assert_eq!(first_agent(&agents).as_deref(), Some("research"));
    assert_eq!(
        tier_neighbour(&agents, "research", 1).as_deref(),
        Some("draft")
    );
    assert_eq!(tier_neighbour(&agents, "draft", 1), None);
    assert_eq!(tier_neighbour(&agents, "research", -1), None);
    assert_eq!(tier_neighbour(&agents, "check", 1), None);
}

#[test]
fn newly_opened_blocks_are_the_ones_not_yet_seen() {
    let open = vec!["b1".to_string(), "b2".to_string()];
    let seen = vec!["b1".to_string()];
    assert_eq!(newly_open(&open, &seen), vec!["b2".to_string()]);
}

#[test]
fn zoom_steps_by_tenths_and_stays_in_bounds() {
    assert_eq!(zoom_step(1.0, 1), 1.1);
    assert_eq!(zoom_step(ZOOM_MAX, 1), ZOOM_MAX);
    assert_eq!(zoom_step(1.0, -1), 0.9);
    assert_eq!(zoom_step(ZOOM_MIN, -1), ZOOM_MIN);
    assert_eq!(fit_zoom(None, 720.0), 1.0);
    assert_eq!(fit_zoom(Some(360.0), 720.0), 0.5);
    assert_eq!(fit_zoom(Some(10_000.0), 720.0), 1.0);
    assert!(stage_width(&team()) > 0.0);
}

#[test]
fn streamed_reply_reveals_whole_words() {
    assert_eq!(count_words("one two  three"), 3);
    assert_eq!(reveal_prefix("one two three", 0), "");
    assert_eq!(reveal_prefix("one two three", 2), "one two ");
    assert_eq!(reveal_prefix("one two three", 9), "one two three");
}

#[test]
fn blank_prompts_do_not_send() {
    assert!(!can_send(""));
    assert!(!can_send("   \n"));
    assert!(can_send("  go  "));
    assert_eq!(steps_summary(1), "1 step");
    assert_eq!(steps_summary(4), "4 steps");
}

#[test]
fn stylesheet_uses_registers_and_respects_reduced_motion() {
    let css = include_str!("../assets/delegated-run-chat.css");
    assert!(!css.contains('#'));
    assert!(!css.contains("rgb("));
    assert!(css.contains("prefers-reduced-motion: reduce"));
    assert!(css.contains("kit-drc__panel"));
    assert!(css.contains("@media (max-width: 599px)"));
}
