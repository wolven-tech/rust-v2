use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::branch_choice_map::{
    Branch, BranchChoiceMap, Consequence, FollowUp, Fork, Risk, fork_step,
};

#[test]
fn j_moves_to_the_next_fork_and_k_to_the_previous_like_the_arrows() {
    assert_eq!(fork_step(&Key::Character("j".into())), Some(1));
    assert_eq!(fork_step(&Key::Character("J".into())), Some(1));
    assert_eq!(fork_step(&Key::Character("k".into())), Some(-1));
    assert_eq!(fork_step(&Key::ArrowRight), Some(1));
    assert_eq!(fork_step(&Key::ArrowLeft), Some(-1));
    assert_eq!(fork_step(&Key::Character("2".into())), None);
}

fn line(text: &str, flag: Option<&str>) -> Consequence {
    Consequence {
        text: text.into(),
        flag_explanation: flag.map(str::to_string),
        reference_url: None,
    }
}

fn option(label: &str) -> Branch {
    Branch {
        branch_label: label.into(),
        branch_mark: None,
        consequences: vec![],
        touched_apps: vec![],
        agent_preferred: false,
        follow_up: None,
    }
}

fn migration_fork() -> Fork {
    Fork {
        fork_id: "f1".into(),
        question_text: "Apply the change now?".into(),
        context_text: None,
        agent_name: "Migration agent".into(),
        model_name: Some("model A".into()),
        agent_mark: None,
        risk_level: Some(Risk::High),
        branches: vec![
            Branch {
                consequences: vec![line("Table locks for 40 seconds", Some("Writes queue."))],
                ..option("Apply now")
            },
            Branch {
                consequences: vec![line("Migration waits for the replica", None)],
                agent_preferred: true,
                follow_up: Some(FollowUp {
                    question_text: "Backfill in the same window?".into(),
                    branches: vec![option("Backfill tonight"), option("Backfill next week")],
                }),
                ..option("Wait for replica")
            },
            option("Stop and report"),
        ],
    }
}

#[test]
fn gallery_at_rest_shows_pager_risk_agent_branches_preference_and_custom_row() {
    fn app() -> Element {
        let second = Fork {
            fork_id: "f2".into(),
            ..migration_fork()
        };
        rsx! { BranchChoiceMap { pending_forks: vec![migration_fork(), second] } }
    }
    let html = render(app);
    assert!(html.contains("1 of 2"));
    let risk = html.find("High risk").unwrap();
    let agent = html.find("Migration agent").unwrap();
    assert!(risk < agent);
    assert!(html.contains("model A"));
    assert_eq!(html.matches("kit-bcm__key").count(), 3 + 2 + 1);
    assert!(html.contains("kit-bcm__tag"));
    assert!(html.contains("pick"));
    let custom = html.find("Write your own instruction").unwrap();
    assert!(custom > html.find("Stop and report").unwrap());
}

#[test]
fn follow_up_preview_is_dimmed_and_its_controls_are_disabled_until_picked() {
    fn app() -> Element {
        rsx! { BranchChoiceMap { pending_forks: vec![migration_fork()] } }
    }
    let html = render(app);
    let follow = &html[html.find("kit-bcm__follow").unwrap()..];
    assert!(follow.starts_with("kit-bcm__follow\" data-live=\"false\""));
    assert!(follow.contains("Backfill tonight"));
    let end = follow.find("</section>").unwrap();
    assert_eq!(follow[..end].matches("disabled").count(), 2);
}

#[test]
fn consequence_lines_share_the_branch_row_band() {
    fn app() -> Element {
        rsx! { BranchChoiceMap { pending_forks: vec![migration_fork()] } }
    }
    let html = render(app);
    let row = &html[html.find("kit-bcm__row").unwrap()..];
    let row = &row[..row.find("</li>").unwrap()];
    let button = row.find("kit-bcm__branch").unwrap();
    let consequences = row.find("kit-bcm__consequences").unwrap();
    assert!(button < consequences);
    assert!(row.contains("Table locks for 40 seconds"));
}

#[test]
fn second_instance_with_branch_picked_shows_live_follow_up_and_no_outcome() {
    fn app() -> Element {
        rsx! { BranchChoiceMap { pending_forks: vec![migration_fork()], initial_pick: Some(1) } }
    }
    let html = render(app);
    assert!(html.contains("data-live=\"true\""));
    assert!(!html.contains("data-live=\"false\""));
    assert!(html.contains("aria-pressed=\"true\""));
    assert!(!html.contains("kit-bcm__outcome"));
    assert!(!html.contains("disabled"));
}

#[test]
fn flagged_consequence_shows_marker_with_note_hidden_at_rest() {
    fn app() -> Element {
        rsx! { BranchChoiceMap { pending_forks: vec![migration_fork()] } }
    }
    let html = render(app);
    assert!(html.contains("kit-bcm__flag"));
    assert!(html.contains("aria-describedby"));
    assert!(!html.contains("role=\"note\""));
    assert!(!html.contains("Writes queue."));
}

fn plain(text: &str) -> Consequence {
    line(text, None)
}

fn branch(
    label: &str,
    lines: Vec<Consequence>,
    preferred: bool,
    follow_up: Option<FollowUp>,
) -> Branch {
    Branch {
        consequences: lines,
        agent_preferred: preferred,
        follow_up,
        ..option(label)
    }
}

fn follow(question: &str, first: &str, second: &str) -> Option<FollowUp> {
    Some(FollowUp {
        question_text: question.into(),
        branches: vec![option(first), option(second)],
    })
}

fn gallery_fork(fork_id: &str) -> Fork {
    Fork {
        fork_id: fork_id.into(),
        question_text: "Apply the schema change now, or after the replica catches up?".into(),
        context_text: None,
        agent_name: "Migration agent".into(),
        model_name: Some("model A".into()),
        agent_mark: None,
        risk_level: Some(Risk::High),
        branches: vec![
            branch(
                "Apply now",
                vec![plain("Table locks for about 40 seconds")],
                false,
                follow(
                    "Notify the owner first?",
                    "Notify now",
                    "Notify after cutover",
                ),
            ),
            branch(
                "Wait for replica",
                vec![plain("Migration finishes once the replica catches up")],
                true,
                follow(
                    "Run the backfill in the same window?",
                    "Backfill tonight",
                    "Backfill next week",
                ),
            ),
            branch(
                "Stop and report",
                vec![plain("No schema change is made")],
                false,
                None,
            ),
        ],
    }
}

fn gallery_app() -> Element {
    let second = gallery_fork("f2");
    rsx! { BranchChoiceMap { pending_forks: vec![gallery_fork("f1"), second] } }
}

fn picked_app() -> Element {
    rsx! { BranchChoiceMap { pending_forks: vec![gallery_fork("f1")], initial_pick: Some(0) } }
}

fn position(html: &str, needle: &str) -> usize {
    html.find(needle)
        .unwrap_or_else(|| panic!("{needle} missing from {html}"))
}

#[test]
fn the_question_card_sits_before_the_tree_and_each_rail_is_hidden_from_assistive_tech() {
    let html = render(gallery_app);
    assert!(position(&html, "kit-bcm__question-card") < position(&html, "kit-bcm__tree-list"));
    assert_eq!(html.matches("kit-bcm__rail").count(), 2);
    assert_eq!(
        html.matches("kit-bcm__rail\" aria-hidden=\"true\"").count(),
        2
    );
}

#[test]
fn each_follow_up_group_sits_right_of_its_consequences_inside_its_own_row() {
    let html = render(gallery_app);
    let cons = position(&html, "kit-bcm__consequences");
    let group = cons + html[cons..].find("kit-bcm__follow").unwrap();
    assert!(!html[cons..group].contains("kit-bcm__row\""));
    assert!(html[group..].starts_with("kit-bcm__follow\""));
}

#[test]
fn both_follow_up_previews_show_dimmed_with_their_options_out_of_tab_order() {
    let html = render(gallery_app);
    assert_eq!(
        html.matches("kit-bcm__follow\" data-live=\"false\"")
            .count(),
        2
    );
    assert_eq!(html.matches("disabled").count(), 4);
    assert!(!html.contains("data-live=\"true\""));
}

#[test]
fn the_preference_and_follow_up_tags_mark_their_nodes_and_the_header_counts_waiting_forks() {
    let html = render(gallery_app);
    assert_eq!(html.matches("kit-bcm__tag").count(), 3);
    assert_eq!(html.matches(">Follow-up<").count(), 2);
    assert!(html.contains("2 waiting"));
    assert!(html.contains("1 of 2"));
    assert_eq!(html.matches("data-current=\"true\"").count(), 1);
    assert_eq!(html.matches("kit-bcm__dot\"").count(), 2);
}

#[test]
fn a_first_branch_picked_makes_its_follow_up_live_and_leaves_the_others_dimmed_without_an_outcome()
{
    let html = render(picked_app);
    assert_eq!(html.matches("data-live=\"true\"").count(), 1);
    assert_eq!(html.matches("data-live=\"false\"").count(), 1);
    assert_eq!(html.matches("disabled").count(), 2);
    assert_eq!(html.matches("data-dimmed=\"true\"").count(), 2);
    assert!(!html.contains("kit-bcm__outcome"));
}
