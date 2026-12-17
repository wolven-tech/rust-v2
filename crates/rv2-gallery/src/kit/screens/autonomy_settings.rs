use crate::kit::Item;
use crate::kit::screens::{Mode, ModePick};
use dioxus::prelude::*;
use rv2_kit::screens::autonomy_settings::{
    ActionClass, ActionRule, AmountLimit, AppEntry, AutonomyLevel, AutonomySettings, Outcome,
    RecentEvent, Setting, WeekCounts,
};

#[component]
pub fn AutonomySettingsDemo() -> Element {
    let mode = use_signal(|| Mode::Data);
    let mut last = use_signal(|| "no action yet".to_string());
    let loading = mode() == Mode::Loading;
    let empty = mode() == Mode::Empty;
    let rule =
        |app: &str, id: &str, class: ActionClass, setting: Setting, fixed: bool, name: &str| {
            ActionRule {
                id: id.into(),
                app_id: app.into(),
                action_name: name.into(),
                detail_text: None,
                mark: None,
                rule_setting: setting,
                default_setting: setting,
                action_class: class,
                is_fixed: fixed,
                amount_limit: None,
                week_counts: WeekCounts {
                    done: 3,
                    asked: 1,
                    blocked: 0,
                },
                recent_events: vec![RecentEvent {
                    what: "Filed reply".into(),
                    outcome: Outcome::Done,
                    occurred_at: "Today, 9:14".into(),
                }],
            }
        };
    let event = |what: &str, outcome: Outcome, when: &str| RecentEvent {
        what: what.into(),
        outcome,
        occurred_at: when.into(),
    };
    let mut credit = rule(
        "payments",
        "credit",
        ActionClass::Risky,
        Setting::Allow,
        false,
        "Issue credit notes",
    );
    credit.amount_limit = Some(AmountLimit {
        amount: 200.0,
        currency: "USD".into(),
    });
    credit.recent_events = vec![event("Credit note 1042", Outcome::Approved, "Today, 8:02")];
    let mut charges = rule(
        "payments",
        "charges",
        ActionClass::Read,
        Setting::Allow,
        false,
        "Read charges",
    );
    charges.recent_events = vec![event("Read charges", Outcome::Done, "Today, 9:14")];
    let mut prices = rule(
        "payments",
        "prices",
        ActionClass::Risky,
        Setting::Never,
        false,
        "Change plan prices",
    );
    prices.recent_events = vec![event("Price change", Outcome::Declined, "Yesterday, 17:40")];
    let app = |id: &str, name: &str, account: &str, mark: &str| AppEntry {
        id: id.into(),
        entry_name: name.into(),
        account: Some(account.into()),
        mark: Some(mark.into()),
    };
    rsx! {
        Item { slug: "autonomy-settings", name: "AutonomySettings",
            ModePick { slug: "autonomy-settings", mode, last: last() }
            div { style: "height: 720px; overflow: auto; border: 1px solid var(--kit-rule-soft);",
                AutonomySettings {
                    initial_level: AutonomyLevel::Balanced,
                    is_loading: loading,
                    is_empty: empty,
                    app_list: vec![
                        app("mail", "Mail", "ops@juniper.example", "Ma"),
                        app("chat", "Team chat", "Juniper Works", "Tc"),
                        app("code", "Code host", "juniper-works", "Co"),
                        app("drive", "Shared drive", "drive@juniper.example", "Dr"),
                        app("payments", "Payments", "finance@juniper.example", "Pa"),
                        app("calendar", "Calendar", "ada@juniper.example", "Ca"),
                        app("browser", "Web browser", "ada@juniper.example", "Wb"),
                    ],
                    action_rules: vec![
                        rule("mail", "read-inbox", ActionClass::Read, Setting::Allow, false, "Read inbox"),
                        rule("mail", "search", ActionClass::Read, Setting::Allow, false, "Search threads"),
                        rule("mail", "file", ActionClass::Write, Setting::Allow, false, "File replies"),
                        rule("mail", "refund", ActionClass::Risky, Setting::Ask, false, "Issue refunds"),
                        rule("mail", "bulk", ActionClass::Risky, Setting::Never, false, "Send bulk email"),
                        rule("chat", "read-channels", ActionClass::Read, Setting::Allow, false, "Read channels"),
                        rule("chat", "post", ActionClass::Write, Setting::Allow, false, "Post messages"),
                        rule("chat", "share-out", ActionClass::Risky, Setting::Ask, false, "Share files outside the team"),
                        rule("chat", "delete-history", ActionClass::Risky, Setting::Never, false, "Delete channel history"),
                        rule("code", "read-repos", ActionClass::Read, Setting::Allow, false, "Read repositories"),
                        rule("code", "open-prs", ActionClass::Write, Setting::Allow, false, "Open pull requests"),
                        rule("code", "merge", ActionClass::Risky, Setting::Ask, false, "Merge to main"),
                        rule("code", "force-push", ActionClass::Risky, Setting::Never, false, "Force-push"),
                        rule("drive", "list", ActionClass::Read, Setting::Allow, false, "List files"),
                        rule("drive", "move", ActionClass::Write, Setting::Allow, false, "Move files"),
                        rule("drive", "sharing", ActionClass::Risky, Setting::Ask, false, "Change sharing settings"),
                        rule("drive", "delete-folders", ActionClass::Risky, Setting::Never, false, "Delete shared folders"),
                        charges,
                        credit,
                        prices,
                        rule("calendar", "read-calendar", ActionClass::Read, Setting::Allow, false, "Read calendar"),
                        rule("calendar", "create-events", ActionClass::Write, Setting::Allow, false, "Create events"),
                        rule("calendar", "outside-invites", ActionClass::Risky, Setting::Ask, false, "Accept invitations from outside"),
                        rule("browser", "read-pages", ActionClass::Read, Setting::Allow, false, "Read pages"),
                        rule("browser", "submit-forms", ActionClass::Risky, Setting::Ask, false, "Submit forms"),
                        rule("browser", "downloads", ActionClass::Risky, Setting::Never, false, "Download files"),
                        rule("mail", "delete-threads", ActionClass::Risky, Setting::Never, true, "Delete threads"),
                        rule("payments", "move-money", ActionClass::Risky, Setting::Never, true, "Move money between accounts"),
                        rule("drive", "share-outside", ActionClass::Risky, Setting::Ask, true, "Share outside the workspace"),
                        rule("browser", "publish", ActionClass::Risky, Setting::Never, true, "Publish to the public web"),
                        rule("code", "delete-repos", ActionClass::Risky, Setting::Never, true, "Delete repositories"),
                        rule("chat", "admin-roles", ActionClass::Risky, Setting::Never, true, "Change admin roles"),
                        rule("drive", "sign", ActionClass::Risky, Setting::Never, true, "Sign contracts"),
                    ],
                    initial_app_id: Some("payments".to_string()),
                    on_change: move |changed: ActionRule| last.set(format!("rule {}", changed.id)),
                    on_preset: move |_: AutonomyLevel| last.set("preset".into()),
                    on_select: move |id: String| last.set(format!("select {id}")),
                    on_connect: move |_| last.set("connect".into()),
                    on_navigate: move |label: String| last.set(format!("navigate {label}")),
                }
            }
        }
    }
}
