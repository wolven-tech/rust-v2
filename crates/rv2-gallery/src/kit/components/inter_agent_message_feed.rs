use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn InterAgentMessageFeedDemo() -> Element {
    use rv2_kit::components::inter_agent_message_feed::{
        Attachment, AttachmentKind, ComposeMessage, DetailCard, Entry, EntryKind,
        InterAgentMessageFeed, Participant,
    };
    let mut last = use_signal(String::new);
    let mut picked = use_signal(|| None::<String>);
    let p = |id: &str, name: &str| Participant {
        participant_id: id.into(),
        display_name: name.into(),
        model_name: Some("model A".into()),
        badge_mark: None,
        logo: None,
    };
    let at = |secs: i64| Some(1_699_920_000 + secs);
    let entry = |id: &str, from: &str, to: &str, kind: EntryKind, body: &str, sent: i64| Entry {
        entry_id: id.into(),
        sender_id: from.into(),
        recipient_ids: vec![to.into()],
        entry_kind: kind,
        body_text: body.into(),
        sent_at: at(sent),
        answers_id: None,
        is_drafting: false,
        attachment_list: vec![],
        detail_card: None,
    };
    let mut task = entry(
        "e1",
        "lead",
        "research",
        EntryKind::TaskRequest,
        "Pull three pricing comparables for the Pro tier. Keep figures in USD per seat.",
        33_120,
    );
    task.attachment_list = vec![Attachment {
        label: "pricing-notes.md".into(),
        kind: Some(AttachmentKind::File),
        preview: None,
        meta: Some("3 KB".into()),
    }];
    let started = entry(
        "e2",
        "writer",
        "lead",
        EntryKind::AgentStarted,
        "Writer started on the pricing summary.",
        33_180,
    );
    let mut answer = entry(
        "e3",
        "research",
        "lead",
        EntryKind::Answer,
        "Three found: Acme at $29, Brightline at $24 and Corva at $39 per seat.",
        34_260,
    );
    answer.answers_id = Some("e1".into());
    answer.attachment_list = vec![Attachment {
        label: "comparables.csv".into(),
        kind: None,
        preview: Some("vendor,seat_price\nAcme,29\nBrightline,24\nCorva,39".into()),
        meta: Some("12 rows".into()),
    }];
    answer.detail_card = Some(DetailCard {
        notes: Some("Sources checked".into()),
        rows: vec![
            ("Sources".into(), "4".into()),
            ("Median seat price".into(), "$29".into()),
        ],
    });
    let broadcast = entry(
        "e4",
        "lead",
        "all",
        EntryKind::Broadcast,
        "Keep answers under 200 words and quote figures from the table.",
        34_800,
    );
    let question = entry(
        "e5",
        "writer",
        "you",
        EntryKind::NeedsPerson,
        "Do we publish the Corva figures? Their pricing page is dated 2023.",
        36_120,
    );
    let mut handover = entry(
        "e6",
        "critic",
        "writer",
        EntryKind::Handover,
        "Handing over once the figures are confirmed.",
        36_300,
    );
    handover.is_drafting = true;
    rsx! {
        Item { slug: "inter-agent-message-feed", name: "InterAgentMessageFeed",
            InterAgentMessageFeed {
                participants: vec![
                    p("lead", "Lead"),
                    p("research", "Research"),
                    p("writer", "Writer"),
                    p("critic", "Critic"),
                ],
                entries: vec![task, started, answer, broadcast, question, handover],
                run_subject: Some("Pricing review".to_string()),
                is_running: true,
                picked_entry_id: picked(),
                on_pick_change: move |id: Option<String>| {
                    last.set(format!("pick {id:?}"));
                    picked.set(id);
                },
                on_compose: move |m: ComposeMessage| last.set(format!("compose {}", m.text)),
                compose_hint: "Message the agents",
            }
            div { class: "gl-out", "data-out": "inter-agent-message-feed", "{last()}" }
        }
    }
}
