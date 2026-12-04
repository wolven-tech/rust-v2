use std::collections::BTreeSet;

use dioxus::prelude::*;
use rv2_kit::components::case_plan_board::{
    CaseFile, CasePlanBoard, Item, Milestone, Phase, Rules, Run, RunEvent, Stage, Task, TaskKind,
    is_satisfied, waits_of,
};

const RULES: Rules = Rules {
    auto_approve: true,
    loop_case: true,
};
const MANUAL: Rules = Rules {
    auto_approve: false,
    loop_case: false,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn stage(id: &str, label: &str) -> Stage {
    Stage {
        id: id.into(),
        label: label.into(),
    }
}

fn item(id: &str, label: &str, arrives_at_ms: Option<u64>) -> Item {
    Item {
        id: id.into(),
        label: label.into(),
        arrives_at_ms,
    }
}

fn task(id: &str, stage_id: &str, label: &str, kind: TaskKind, entry: &[&str]) -> Task {
    Task {
        id: id.into(),
        stage_id: stage_id.into(),
        label: label.into(),
        kind,
        performer: "Ledger model".into(),
        entry: entry.iter().map(|e| e.to_string()).collect(),
        ..Task::default()
    }
}

fn milestone(id: &str, stage_id: &str, label: &str, entry: &[&str]) -> Milestone {
    Milestone {
        id: id.into(),
        stage_id: stage_id.into(),
        label: label.into(),
        entry: entry.iter().map(|e| e.to_string()).collect(),
    }
}

fn single(tasks: Vec<Task>, items: Vec<Item>, milestones: Vec<Milestone>) -> CaseFile {
    CaseFile {
        case_id: "case".into(),
        name: "Claim".into(),
        stages: vec![stage("s", "Intake")],
        items,
        tasks,
        milestones,
        ..CaseFile::default()
    }
}

/// Advances `ms` of run time in 200 ms steps; returns what changed.
fn step_for(
    run: &mut Run,
    case: &CaseFile,
    rules: Rules,
    ms: u64,
    held: bool,
    clock: u64,
) -> Vec<RunEvent> {
    let mut events = Vec::new();
    for _ in 0..ms / 200 {
        events.extend(run.advance(case, rules, 200, held, clock));
    }
    events
}

fn phase(run: &Run, id: &str) -> Phase {
    run.phase(id)
}

/// The three-claim sample the gallery shows, with the first case at rest.
fn sample_cases() -> Vec<CaseFile> {
    let intake = || {
        vec![
            stage("intake", "Intake"),
            stage("assess", "Assessment"),
            stage("settle", "Settlement"),
        ]
    };
    let kitchen = CaseFile {
        case_id: "claim-kitchen".into(),
        name: "Kitchen flood".into(),
        detail: Some("Water damage, opened 3 days ago".into()),
        stages: intake(),
        items: vec![
            item("form", "Claim form", None),
            item("policy", "Policy", None),
            item("photos", "Photos", Some(6_000)),
        ],
        tasks: vec![
            Task {
                duration_ms: Some(3_000),
                ..task(
                    "read",
                    "intake",
                    "Read the claim",
                    TaskKind::Agent,
                    &["form"],
                )
            },
            Task {
                duration_ms: Some(3_000),
                ..task(
                    "cover",
                    "intake",
                    "Check the cover",
                    TaskKind::Agent,
                    &["policy"],
                )
            },
            Task {
                duration_ms: Some(60_000),
                ..task(
                    "assess",
                    "assess",
                    "Assess the damage",
                    TaskKind::Agent,
                    &["photos", "cover"],
                )
            },
            Task {
                duration_ms: Some(2_000),
                ..task(
                    "price",
                    "assess",
                    "Price the repair",
                    TaskKind::Agent,
                    &["assess"],
                )
            },
            Task {
                optional: true,
                ..task(
                    "visit",
                    "assess",
                    "Site visit",
                    TaskKind::Person,
                    &["assess"],
                )
            },
            task(
                "payout",
                "settle",
                "Approve the payout",
                TaskKind::Person,
                &["covered"],
            ),
            task("pay", "settle", "Pay out", TaskKind::Tool, &["payout"]),
        ],
        milestones: vec![
            milestone("covered", "intake", "Claim covered", &["read", "cover"]),
            milestone("settled", "settle", "Claim settled", &["pay"]),
        ],
        ..CaseFile::default()
    };
    let bicycle = CaseFile {
        case_id: "claim-bicycle".into(),
        name: "Stolen bicycle".into(),
        stages: intake(),
        items: vec![
            item("report", "Police report", None),
            item("receipt", "Receipt", None),
        ],
        tasks: vec![task(
            "log",
            "intake",
            "Log the report",
            TaskKind::Tool,
            &["report"],
        )],
        milestones: vec![milestone(
            "owned",
            "intake",
            "Ownership confirmed",
            &["log"],
        )],
        ..CaseFile::default()
    };
    let windscreen = CaseFile {
        case_id: "claim-windscreen".into(),
        name: "Cracked windscreen".into(),
        stages: intake(),
        items: vec![item("photo", "Crack photo", None)],
        tasks: vec![task(
            "grade",
            "intake",
            "Grade the crack",
            TaskKind::Agent,
            &["photo"],
        )],
        milestones: vec![milestone("paid", "settle", "Glazier paid", &["grade"])],
        ..CaseFile::default()
    };
    vec![kitchen, bicycle, windscreen]
}

fn gallery() -> Element {
    rsx! {
        CasePlanBoard {
            cases: sample_cases(),
            default_case_id: Some("claim-kitchen".to_string()),
            start_at_ms: 12_000,
            auto_approve: false,
        }
    }
}

fn single_board() -> Element {
    let case = single(
        vec![task("read", "s", "Read the claim", TaskKind::Agent, &[])],
        vec![],
        vec![],
    );
    rsx! {
        CasePlanBoard {
            name: case.name.clone(),
            stages: case.stages.clone(),
            tasks: case.tasks.clone(),
        }
    }
}

fn count(html: &str, needle: &str) -> usize {
    html.matches(needle).count()
}

#[test]
fn task_with_two_entries_waits_until_both_items_arrive() {
    let case = single(
        vec![task(
            "read",
            "s",
            "Read the claim",
            TaskKind::Agent,
            &["form", "policy"],
        )],
        vec![
            item("form", "Claim form", Some(1_000)),
            item("policy", "Policy", Some(2_000)),
        ],
        vec![],
    );
    let mut run = Run::fresh(&case, &BTreeSet::new(), 0);
    run.advance(&case, RULES, 200, false, 0);
    assert_eq!(phase(&run, "read"), Phase::Waiting);
    assert_eq!(
        waits_of(&case, &run, &case.tasks[0].entry),
        vec![
            ("Claim form".to_string(), false),
            ("Policy".to_string(), false)
        ]
    );

    run.advance(&case, RULES, 200, false, 1_000);
    assert_eq!(phase(&run, "read"), Phase::Waiting);
    assert_eq!(
        waits_of(&case, &run, &case.tasks[0].entry),
        vec![
            ("Claim form".to_string(), true),
            ("Policy".to_string(), false)
        ]
    );

    run.advance(&case, RULES, 200, false, 2_000);
    assert_eq!(phase(&run, "read"), Phase::Ready);
}

#[test]
fn ready_task_starts_and_works_without_any_action() {
    let case = single(
        vec![task("read", "s", "Read the claim", TaskKind::Agent, &[])],
        vec![],
        vec![],
    );
    let mut run = Run::fresh(&case, &BTreeSet::new(), 0);
    step_for(&mut run, &case, RULES, 1_400, false, 0);
    assert_eq!(phase(&run, "read"), Phase::Working);
}

#[test]
fn person_task_waits_for_its_approve_action_when_auto_approve_is_off() {
    let case = single(
        vec![task(
            "payout",
            "s",
            "Approve the payout",
            TaskKind::Person,
            &[],
        )],
        vec![],
        vec![],
    );
    let mut run = Run::fresh(&case, &BTreeSet::new(), 0);
    step_for(&mut run, &case, MANUAL, 10_000, false, 0);
    assert_eq!(phase(&run, "payout"), Phase::Awaiting);
    run.approve("payout");
    assert_eq!(phase(&run, "payout"), Phase::Done);
}

#[test]
fn auto_approve_completes_a_person_task_after_a_pause() {
    let case = single(
        vec![task(
            "payout",
            "s",
            "Approve the payout",
            TaskKind::Person,
            &[],
        )],
        vec![],
        vec![],
    );
    let mut run = Run::fresh(&case, &BTreeSet::new(), 0);
    step_for(&mut run, &case, RULES, 2_000, false, 0);
    assert_eq!(phase(&run, "payout"), Phase::Awaiting);
    step_for(&mut run, &case, RULES, 2_000, false, 0);
    assert_eq!(phase(&run, "payout"), Phase::Done);
}

#[test]
fn optional_task_stays_dormant_until_planned_then_waits() {
    let mut visit = task("visit", "s", "Site visit", TaskKind::Person, &[]);
    visit.optional = true;
    let case = single(vec![visit], vec![], vec![]);
    let mut run = Run::fresh(&case, &BTreeSet::new(), 0);
    step_for(&mut run, &case, RULES, 5_000, false, 0);
    assert_eq!(phase(&run, "visit"), Phase::Dormant);

    run.plan("visit");
    assert_eq!(phase(&run, "visit"), Phase::Waiting);
    assert!(run.planned.contains("visit"));
}

#[test]
fn milestone_is_not_reached_until_every_entry_is_done() {
    let case = single(
        vec![
            Task {
                duration_ms: Some(1_000),
                ..task("read", "s", "Read the claim", TaskKind::Agent, &[])
            },
            Task {
                duration_ms: Some(4_000),
                ..task("cover", "s", "Check the cover", TaskKind::Agent, &[])
            },
        ],
        vec![],
        vec![milestone(
            "covered",
            "s",
            "Claim covered",
            &["read", "cover"],
        )],
    );
    let mut run = Run::fresh(&case, &BTreeSet::new(), 0);
    step_for(&mut run, &case, MANUAL, 3_000, false, 0);
    assert!(!is_satisfied(&case, &run, "covered"));
    assert!(!run.reached.contains_key("covered"));

    let events = step_for(&mut run, &case, MANUAL, 4_000, false, 0);
    assert!(is_satisfied(&case, &run, "covered"));
    assert!(events.contains(&RunEvent::Reached("covered".into())));
}

#[test]
fn held_run_changes_no_state() {
    let case = single(
        vec![task("read", "s", "Read the claim", TaskKind::Agent, &[])],
        vec![],
        vec![],
    );
    let mut run = Run::fresh(&case, &BTreeSet::new(), 0);
    let events = step_for(&mut run, &case, RULES, 5_000, true, 0);
    assert!(events.is_empty());
    assert_eq!(run.elapsed_ms, 0);
    assert_eq!(phase(&run, "read"), Phase::Waiting);
}

#[test]
fn closed_case_stays_closed_without_loop() {
    let case = single(
        vec![Task {
            duration_ms: Some(400),
            ..task("read", "s", "Read the claim", TaskKind::Agent, &[])
        }],
        vec![],
        vec![],
    );
    let mut run = Run::fresh(&case, &BTreeSet::new(), 0);
    let events = step_for(&mut run, &case, MANUAL, 5_000, false, 0);
    assert!(run.closed);
    assert!(events.contains(&RunEvent::Closed));
}

#[test]
fn closed_case_starts_again_with_loop() {
    let case = single(
        vec![Task {
            duration_ms: Some(400),
            ..task("read", "s", "Read the claim", TaskKind::Agent, &[])
        }],
        vec![],
        vec![],
    );
    let mut run = Run::fresh(&case, &BTreeSet::new(), 0);
    step_for(&mut run, &case, RULES, 2_000, false, 0);
    assert!(run.closed);
    step_for(&mut run, &case, RULES, 1_600, false, 0);
    assert!(!run.closed);
    assert_ne!(phase(&run, "read"), Phase::Done);
}

#[test]
fn gallery_shows_three_tabs_with_the_first_open() {
    let html = render(gallery);
    assert!(html.contains("role=\"tablist\""));
    assert_eq!(count(&html, "role=\"tab\""), 3);
    assert_eq!(count(&html, "aria-selected=\"true\""), 1);
    assert_eq!(count(&html, "tabindex=\"-1\""), 2);
}

#[test]
fn gallery_at_rest_shows_the_intake_check_and_the_working_damage_assessment() {
    let html = render(gallery);
    assert!(html.contains("Read the claim"));
    assert!(html.contains("Claim covered"));
    assert!(html.contains("kit-case-plan__milestone is-reached"));
    assert!(html.contains("kit-case-plan__task is-working"));
    assert!(html.contains("Working"));
}

#[test]
fn gallery_shows_the_dormant_site_visit_with_a_plan_action_and_no_running_word() {
    let html = render(gallery);
    let start = html.find("Site visit").expect("site visit rendered");
    let card = html[start..]
        .split("kit-case-plan__task")
        .next()
        .expect("split yields at least one part");
    assert!(card.contains("Not planned"));
    assert!(card.contains("Plan task"));
    assert!(!card.contains("Working"));
}

#[test]
fn gallery_shows_the_payout_awaiting_approval_with_its_approve_action() {
    let html = render(gallery);
    assert!(html.contains("Awaiting approval"));
    assert!(html.contains("kit-case-plan__action"));
    assert!(html.contains("Approve"));
}

#[test]
fn gallery_offers_pause_and_restart_in_the_toolbar() {
    let html = render(gallery);
    assert!(html.contains("Pause"));
    assert!(html.contains("Restart"));
}

#[test]
fn single_case_board_renders_without_a_tab_row() {
    let html = render(single_board);
    assert!(html.contains("Read the claim"));
    assert!(!html.contains("role=\"tablist\""));
}
