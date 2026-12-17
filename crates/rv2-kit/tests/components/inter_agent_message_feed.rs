use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::inter_agent_message_feed::{
    AttachmentKind, Entry, EntryKind, FeedKey, InterAgentMessageFeed, Participant, active_mention,
    attachment_kind, complete_mention, is_awaiting_you, mention_candidates, next_entry,
    parse_recipients, quote_text, visible_indices,
};

fn participant(id: &str, name: &str) -> Participant {
    Participant {
        participant_id: id.to_string(),
        display_name: name.to_string(),
        model_name: None,
        badge_mark: None,
        logo: None,
    }
}

fn entry(id: &str, sender: &str, to: &[&str], kind: EntryKind) -> Entry {
    Entry {
        entry_id: id.to_string(),
        sender_id: sender.to_string(),
        recipient_ids: to.iter().map(|s| s.to_string()).collect(),
        entry_kind: kind,
        body_text: format!("body {id}"),
        sent_at: None,
        answers_id: None,
        is_drafting: false,
        attachment_list: vec![],
        detail_card: None,
    }
}

#[test]
fn needs_you_point_stays_awaiting_until_answered() {
    let mut entries = vec![entry("q", "p1", &["you"], EntryKind::NeedsPerson)];
    assert!(is_awaiting_you(&entries, 0));
    let mut answer = entry("r", "you", &["p1"], EntryKind::Answer);
    answer.answers_id = Some("q".into());
    entries.push(answer);
    assert!(!is_awaiting_you(&entries, 0));
}

#[test]
fn mention_picks_recipient_and_completes_token() {
    let people = vec![participant("ada", "Ada Lovelace"), participant("bo", "Bo")];
    assert_eq!(active_mention("hi @ad"), Some("ad".to_string()));
    assert_eq!(mention_candidates(&people, "ad").len(), 1);
    assert_eq!(
        parse_recipients("@AdaLovelace check this", &people, None),
        vec!["ada".to_string()]
    );
    assert_eq!(
        parse_recipients("plain", &people, None),
        vec!["all".to_string()]
    );
    assert_eq!(
        parse_recipients("plain", &people, Some("bo")),
        vec!["bo".to_string()]
    );
    assert_eq!(complete_mention("hi @ad", &people[0]), "hi @AdaLovelace ");
}

#[test]
fn feed_participant_filter_and_roving_keys() {
    let entries = vec![
        entry("1", "ada", &["bo"], EntryKind::TaskRequest),
        entry("2", "cy", &["all"], EntryKind::Broadcast),
    ];
    assert_eq!(visible_indices(&entries, Some("bo")), vec![0, 1]);
    assert_eq!(visible_indices(&entries, Some("ada")), vec![0, 1]);
    assert_eq!(next_entry(2, 0, FeedKey::Down), Some(1));
    assert_eq!(next_entry(0, 0, FeedKey::Down), None);
}

#[test]
fn feed_attachment_kind_from_label() {
    assert_eq!(attachment_kind("src/", None), AttachmentKind::Folder);
    assert_eq!(attachment_kind("data.csv", None), AttachmentKind::Table);
    assert_eq!(attachment_kind("notes.md", None), AttachmentKind::File);
    assert_eq!(quote_text("abcdef", 3), "abc…");
}

#[test]
fn feed_renders_awaiting_tag() {
    fn app() -> Element {
        let people = vec![participant("p1", "Planner")];
        let entries = vec![entry("q", "p1", &["you"], EntryKind::NeedsPerson)];
        rsx! { InterAgentMessageFeed { participants: people, entries, feed_name: "Run" } }
    }
    assert!(render(app).contains("Awaiting you"));
}
