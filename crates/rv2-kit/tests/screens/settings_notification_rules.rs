use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::screens::settings_notification_rules::{
    Delivery, Digest, NotificationType, NotificationValues, QuietHours, SettingsNotificationRules,
    WeeklyReport, channel_label, set_all,
};

fn notification_values() -> (Digest, WeeklyReport, Vec<NotificationType>, QuietHours) {
    (
        Digest {
            is_enabled: false,
            send_time: "08:30".into(),
            time_zone: "Europe/Bucharest".into(),
            includes: vec![],
        },
        WeeklyReport {
            is_enabled: true,
            day: "Monday".into(),
        },
        vec![NotificationType {
            id: "reminders".into(),
            type_name: "Task reminders".into(),
            type_note: "Due today".into(),
            delivery: Delivery::Both,
        }],
        QuietHours {
            is_enabled: false,
            start_time: "22:00".into(),
            end_time: "07:00".into(),
        },
    )
}

fn notifications_app() -> Element {
    let (digest, weekly, types, quiet) = notification_values();
    rsx! {
        SettingsNotificationRules { digest, weekly_report: weekly, types, quiet_hours: quiet }
    }
}

#[test]
fn notification_channels_and_set_all_follow_the_spec() {
    assert_eq!(
        channel_label("Task reminders"),
        "Channel for Task reminders"
    );
    assert_eq!(Delivery::parse("email"), Delivery::Email);
    let (digest, weekly, types, quiet) = notification_values();
    let mut values = NotificationValues {
        digest,
        weekly_report: weekly,
        types,
        quiet_hours: quiet,
    };
    set_all(&mut values, Delivery::Inbox);
    assert!(values.types.iter().all(|t| t.delivery == Delivery::Inbox));
}

#[test]
fn notifications_hide_dependent_rows_while_switched_off() {
    let html = render(notifications_app);
    assert!(!html.contains("Send time"));
    assert!(!html.contains("From"));
    assert!(html.contains("Channel for Task reminders"));
}
