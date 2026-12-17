use crate::kit::Item;
use crate::kit::screens::FRAME_HEIGHT;
use dioxus::prelude::*;
use rv2_kit::screens::settings_notification_rules::{
    Delivery, Digest, NotificationType, QuietHours, SettingsNotificationRules, WeeklyReport,
};

#[component]
pub fn SettingsNotificationRulesDemo() -> Element {
    let mut last = use_signal(|| "no change yet".to_string());
    rsx! {
        Item { slug: "settings-notification-rules", name: "SettingsNotificationRules",
            div { class: "gl-canvas", style: FRAME_HEIGHT,
                SettingsNotificationRules {
                    digest: Digest { is_enabled: true, send_time: "08:30".into(), time_zone: "Europe/Bucharest".into(), includes: vec!["Tasks".into()] },
                    weekly_report: WeeklyReport { is_enabled: true, day: "Monday".into() },
                    types: vec![
                        NotificationType { id: "reminders".into(), type_name: "Task reminders".into(), type_note: "Due today or overdue".into(), delivery: Delivery::Both },
                        NotificationType { id: "mentions".into(), type_name: "Mentions".into(), type_note: "When someone names you".into(), delivery: Delivery::Inbox },
                        NotificationType { id: "runs".into(), type_name: "Run finished".into(), type_note: "An agent run completes".into(), delivery: Delivery::Email },
                    ],
                    quiet_hours: QuietHours { is_enabled: true, start_time: "22:00".into(), end_time: "07:00".into() },
                    on_save: move |values: rv2_kit::screens::settings_notification_rules::NotificationValues| last.set(format!("on_save types={}", values.types.len())),
                }
            }
            p { class: "gl-out", "data-out": "settings-notification-rules", "{last()}" }
        }
    }
}
