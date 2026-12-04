use dioxus::prelude::*;
use rv2_kit::components::case_plan_board::{
    CaseFile, CasePlanBoard, Item, Milestone, Stage, Task, TaskKind,
};

fn stages() -> Vec<Stage> {
    vec![
        Stage {
            id: "intake".into(),
            label: "Intake".into(),
        },
        Stage {
            id: "assess".into(),
            label: "Assessment".into(),
        },
        Stage {
            id: "settle".into(),
            label: "Settlement".into(),
        },
    ]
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
        performer: match kind {
            TaskKind::Agent => "Assessor agent".into(),
            TaskKind::Person => "Claims handler".into(),
            TaskKind::Tool => "Payments tool".into(),
        },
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

fn kitchen() -> CaseFile {
    CaseFile {
        case_id: "kitchen".into(),
        name: "Kitchen flood".into(),
        detail: Some("Water damage, reported Monday".into()),
        stages: stages(),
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
    }
}

fn bicycle() -> CaseFile {
    CaseFile {
        case_id: "bicycle".into(),
        name: "Stolen bicycle".into(),
        stages: stages(),
        items: vec![
            item("report", "Police report", None),
            item("receipt", "Receipt", Some(4_000)),
        ],
        tasks: vec![
            Task {
                duration_ms: Some(2_000),
                ..task(
                    "log",
                    "intake",
                    "Log the report",
                    TaskKind::Tool,
                    &["report"],
                )
            },
            Task {
                duration_ms: Some(2_500),
                ..task(
                    "verify",
                    "intake",
                    "Verify the receipt",
                    TaskKind::Agent,
                    &["receipt", "log"],
                )
            },
            Task {
                duration_ms: Some(2_000),
                ..task(
                    "value",
                    "assess",
                    "Value the bike",
                    TaskKind::Agent,
                    &["verify"],
                )
            },
            task(
                "signoff",
                "settle",
                "Sign off",
                TaskKind::Person,
                &["value"],
            ),
            task(
                "refund",
                "settle",
                "Refund the bike",
                TaskKind::Tool,
                &["signoff"],
            ),
        ],
        milestones: vec![
            milestone("owned", "intake", "Ownership confirmed", &["verify"]),
            milestone("paid", "settle", "Claim settled", &["refund"]),
        ],
        ..CaseFile::default()
    }
}

fn windscreen() -> CaseFile {
    CaseFile {
        case_id: "windscreen".into(),
        name: "Cracked windscreen".into(),
        stages: stages(),
        items: vec![item("photo", "Crack photo", None)],
        tasks: vec![
            Task {
                duration_ms: Some(2_000),
                ..task(
                    "grade",
                    "intake",
                    "Grade the crack",
                    TaskKind::Agent,
                    &["photo"],
                )
            },
            Task {
                optional: true,
                ..task(
                    "glazier",
                    "assess",
                    "Book the glazier",
                    TaskKind::Person,
                    &["grade"],
                )
            },
            task(
                "pay",
                "settle",
                "Pay the glazier",
                TaskKind::Tool,
                &["grade"],
            ),
        ],
        milestones: vec![milestone("fixed", "settle", "Glass fitted", &["pay"])],
        ..CaseFile::default()
    }
}

#[component]
pub fn CasePlanBoardDemo() -> Element {
    let mut last = use_signal(|| "Nothing yet".to_string());
    rsx! {
        div { class: "kit-gallery-demo",
            CasePlanBoard {
                cases: vec![kitchen(), bicycle(), windscreen()],
                default_case_id: Some("kitchen".to_string()),
                start_at_ms: 12_000,
                auto_approve: false,
                on_case_change: move |id: String| last.set(format!("Opened case {id}")),
                on_approve: move |id: String| last.set(format!("Approved {id}")),
                on_plan: move |id: String| last.set(format!("Planned {id}")),
            }
            p { class: "kit-gallery-demo__last", role: "status", "Last action: {last}" }
        }
    }
}
