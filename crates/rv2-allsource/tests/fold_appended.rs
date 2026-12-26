//! `fold_appended`: the view a write handler answers with, folded from the
//! state it already read plus the event it just appended, must equal what a
//! read-back of the whole stream would fold.

use allsource::{Event, fold_events};
use chrono::{DateTime, Utc};
use rv2_allsource::{PostFolder, UserFolder, fold_appended};
use rv2_events::DomainEvent;
use uuid::Uuid;

fn at(s: &str) -> DateTime<Utc> {
    s.parse().unwrap()
}

/// The event as Core would hand it back on a read.
fn stored(event: &DomainEvent, version: i64) -> Event {
    Event {
        id: format!("evt-{version}"),
        event_type: event.event_type().to_string(),
        entity_id: event.stream_id(),
        payload: serde_json::to_value(event).unwrap(),
        metadata: serde_json::Value::Null,
        timestamp: "2099-12-31T23:59:59Z".into(),
        version: Some(version),
        tenant_id: Some("default".into()),
        valid_from: None,
        valid_to: None,
    }
}

#[test]
fn a_post_edit_folded_locally_matches_a_read_back_of_the_stream() {
    let id = Uuid::from_u128(10);
    let created = DomainEvent::PostCreated {
        id,
        author_id: Uuid::from_u128(1),
        title: "first".into(),
        content: "body".into(),
        occurred_at: at("2024-03-01T12:00:00Z"),
    };
    let edited = DomainEvent::PostEdited {
        id,
        occurred_at: at("2024-04-01T12:00:00Z"),
        title: Some("patched".into()),
        content: None,
    };

    let existing = fold_events::<PostFolder>(&[stored(&created, 1)]).unwrap();
    let local = fold_appended::<PostFolder>(existing, &edited);
    let read_back = fold_events::<PostFolder>(&[stored(&created, 1), stored(&edited, 2)]);

    assert_eq!(local, read_back);
    assert_eq!(local.unwrap().title, "patched");
}

#[test]
fn a_profile_update_folded_locally_matches_a_read_back_of_the_stream() {
    let id = Uuid::from_u128(20);
    let registered = DomainEvent::UserRegistered {
        id,
        email: "a@example.com".into(),
        full_name: None,
        avatar_url: None,
        occurred_at: at("2024-03-01T12:00:00Z"),
    };
    let updated = DomainEvent::UserProfileUpdated {
        id,
        occurred_at: at("2024-04-01T12:00:00Z"),
        full_name: Some(Some("Ada".into())),
        avatar_url: None,
    };

    let existing = fold_events::<UserFolder>(&[stored(&registered, 1)]).unwrap();
    let local = fold_appended::<UserFolder>(existing, &updated);
    let read_back = fold_events::<UserFolder>(&[stored(&registered, 1), stored(&updated, 2)]);

    assert_eq!(local, read_back);
    assert_eq!(local.unwrap().full_name.as_deref(), Some("Ada"));
}

#[test]
fn a_delete_folded_locally_yields_no_post() {
    let id = Uuid::from_u128(10);
    let created = DomainEvent::PostCreated {
        id,
        author_id: Uuid::from_u128(1),
        title: "first".into(),
        content: "body".into(),
        occurred_at: at("2024-03-01T12:00:00Z"),
    };
    let existing = fold_events::<PostFolder>(&[stored(&created, 1)]).unwrap();
    let deleted = DomainEvent::PostDeleted {
        id,
        occurred_at: at("2024-05-01T12:00:00Z"),
    };
    assert_eq!(fold_appended::<PostFolder>(existing, &deleted), None);
}
