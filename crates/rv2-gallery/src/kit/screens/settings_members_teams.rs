use crate::kit::Item;
use crate::kit::screens::FRAME_HEIGHT;
use dioxus::prelude::*;
use rv2_kit::screens::settings_members_teams::{
    Member, MemberRole, Seats, SettingsMembersTeams, Team,
};

fn member(id: &str, name: &str, role: MemberRole, usage: f64, invited: bool) -> Member {
    Member {
        id: id.into(),
        display_name: Some(name.into()),
        email_address: format!("{}@northwind.example", name.to_lowercase()),
        member_role: role,
        plan_name: "Team".into(),
        usage_ratio: usage,
        is_invited: invited,
    }
}

#[component]
pub fn SettingsMembersTeamsDemo() -> Element {
    let mut last = use_signal(|| "no action yet".to_string());
    rsx! {
        Item { slug: "settings-members-teams", name: "SettingsMembersTeams",
            div { class: "gl-canvas", style: FRAME_HEIGHT,
                SettingsMembersTeams {
                    member_list: vec![
                        member("m1", "Ada", MemberRole::Admin, 0.42, false),
                        member("m2", "Grace", MemberRole::Member, 0.8, false),
                        member("m3", "Linus", MemberRole::Member, 0.15, false),
                        member("m4", "Mira", MemberRole::Viewer, 0.0, true),
                        member("m5", "Tove", MemberRole::Viewer, 0.31, false),
                    ],
                    team_list: vec![Team { id: "t1".into(), display_name: "Core".into(), member_ids: vec!["m1".into(), "m2".into()] }],
                    seats: Seats { used: 5, total: 10 },
                    current_user_id: "m1".to_string(),
                    on_invite: move |(emails, role): (Vec<String>, MemberRole)| last.set(format!("on_invite {} {}", emails.len(), role.as_str())),
                    on_change_role: move |(id, role): (String, MemberRole)| last.set(format!("on_change_role {id} {}", role.as_str())),
                    on_remove: move |id: String| last.set(format!("on_remove {id}")),
                    on_bulk: move |(ids, action, _value): (Vec<String>, rv2_kit::screens::settings_members_teams::BulkAction, Option<String>)| last.set(format!("on_bulk {} {:?}", ids.len(), action)),
                    on_export: move |_| last.set("on_export".to_string()),
                    on_create_team: move |_| last.set("on_create_team".to_string()),
                    on_edit_team: move |id: String| last.set(format!("on_edit_team {id}")),
                    on_navigate: move |label: String| last.set(format!("navigate {label}")),
                }
            }
            p { class: "gl-out", "data-out": "settings-members-teams", "{last()}" }
        }
    }
}
