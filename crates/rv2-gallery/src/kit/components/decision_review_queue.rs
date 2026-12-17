use crate::kit::{Item, NOW_MS};
use dioxus::prelude::*;

#[component]
pub fn DecisionReviewQueueDemo() -> Element {
    use rv2_kit::components::decision_review_queue::{
        BodyFormat, DecideEvent, DecisionReviewQueue, FileChange, FlagNote, PlanStep, ReviewItem,
        ReviewRisk,
    };
    let mut last = use_signal(String::new);
    let item = |id: &str,
                title: &str,
                agent: &str,
                kind: &str,
                risk: ReviewRisk,
                conf: f64,
                waited_secs: i64|
     -> ReviewItem {
        ReviewItem {
            item_id: id.into(),
            item_title: title.into(),
            agent_name: agent.into(),
            model_name: Some("model A".into()),
            item_kind: kind.into(),
            risk_level: risk,
            confidence_score: conf,
            created_at: NOW_MS as i64 / 1000 - waited_secs,
            agent_reasoning: Some(format!(
                "{title}: the proposed change matches the source record."
            )),
            body_heading: None,
            body_text: None,
            body_format: BodyFormat::Text,
            flags: vec![],
            file_changes: vec![],
            plan_steps: vec![],
            cited_sources: vec!["PR #412".into()],
        }
    };
    let mut changelog = item(
        "i1",
        "Update release notes",
        "Release agent",
        "Code change",
        ReviewRisk::High,
        0.92,
        3_000,
    );
    changelog.body_heading = Some("Release notes".into());
    changelog.body_text = Some("Adds the tactile kit to the 1.4.0 notes.".into());
    changelog.body_format = BodyFormat::Text;
    changelog.flags = vec![FlagNote {
        phrase: "tactile".into(),
        note: "Not in the release notes".into(),
    }];
    changelog.file_changes = vec![
        FileChange {
            path: "CHANGELOG.md".into(),
            lines_added: Some(3),
            lines_removed: Some(1),
            diff_text: Some(
                " ## 1.4.0\n-- Adds kit\n+- Adds the tactile kit\n+- Adds the readout kit\n+- Adds the overlay kit\n Fixes build"
                    .into(),
            ),
        },
        FileChange {
            path: "src/kit.rs".into(),
            lines_added: Some(5),
            lines_removed: Some(2),
            diff_text: Some(
                " pub mod tactile;\n-pub mod old_tactile;\n-pub mod legacy;\n+pub mod tactile_v2;\n+pub mod readout;\n+pub mod overlay;\n+pub mod catalogue;\n+pub mod tokens;\n pub mod grid;"
                    .into(),
            ),
        },
    ];
    let mut stale = item(
        "i2",
        "Clean up stale branches",
        "Release agent",
        "Plan",
        ReviewRisk::High,
        0.55,
        300,
    );
    stale.plan_steps = vec![
        PlanStep {
            step_title: "List branches merged before 1 Oct".into(),
            tool_name: Some("Git".into()),
            step_detail: None,
            flagged: false,
        },
        PlanStep {
            step_title: "Delete the 14 listed remote branches".into(),
            tool_name: Some("Git".into()),
            step_detail: None,
            flagged: true,
        },
    ];
    let mut clause = item(
        "i3",
        "Update renewal clause",
        "Legal agent",
        "Contract edit",
        ReviewRisk::Medium,
        0.72,
        540,
    );
    clause.body_text = Some("Renewal notice moves from 30 to 60 days.".into());
    let mut refund = item(
        "i4",
        "Refund duplicate charge",
        "Billing agent",
        "Refund",
        ReviewRisk::Medium,
        0.81,
        900,
    );
    refund.body_text = Some("Refund 49.00 on order 1182.".into());
    let mut message = item(
        "i5",
        "Reply to partner message",
        "Support agent",
        "Message",
        ReviewRisk::Low,
        0.64,
        1_500,
    );
    message.body_text = Some("Thanks, the June date works for us.".into());
    let mut access = item(
        "i6",
        "Grant calendar access",
        "Scheduling agent",
        "Access",
        ReviewRisk::Medium,
        0.48,
        2_400,
    );
    access.body_text = Some("Read and write access to the Team calendar.".into());
    let drafts = item(
        "i7",
        "Archive old drafts",
        "Docs agent",
        "Edit",
        ReviewRisk::Low,
        0.6,
        1_800,
    );
    let tag = item(
        "i8",
        "Rename release tag",
        "Release agent",
        "Edit",
        ReviewRisk::Low,
        0.9,
        60,
    );
    let items = vec![
        changelog, stale, clause, refund, message, access, drafts, tag,
    ];
    rsx! {
        Item { slug: "decision-review-queue", name: "DecisionReviewQueue",
            DecisionReviewQueue {
                review_items: items,
                board_title: "Review queue",
                reviewed_before: 24usize,
                reject_reasons: vec!["Off-policy".to_string(), "Wrong facts".to_string()],
                current_time: NOW_MS as i64 / 1000,
                on_decide: move |e: DecideEvent| last.set(format!("{:?} {}", e.result.outcome, e.item.item_id)),
                on_undo: move |e: DecideEvent| last.set(format!("undo {}", e.item.item_id)),
                on_skip: move |i: ReviewItem| last.set(format!("skip {}", i.item_id)),
            }
            div { class: "gl-out", "data-out": "decision-review-queue", "{last()}" }
        }
    }
}
