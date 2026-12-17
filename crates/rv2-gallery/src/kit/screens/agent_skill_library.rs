use crate::kit::Item;
use dioxus::prelude::*;
use rv2_kit::screens::agent_skill_library::{
    AgentSkillLibrary, NewSkill, Requirement, SkillRecord, SkillSource, SkillUsage,
};

fn skill(id: &str, name: &str, installed: bool, source: SkillSource) -> SkillRecord {
    SkillRecord {
        id: id.into(),
        entry_name: name.into(),
        entry_description: format!("{name} for weekly work"),
        category_name: if id == "d" { "Sales" } else { "Ops" }.into(),
        source_kind: source,
        author_name: None,
        version_label: Some("1.2".into()),
        is_installed: installed,
        is_enabled: installed,
        weekly_use_count: installed.then_some(9),
        install_count: (!installed).then_some(1200),
        trigger_phrases: vec!["weekly report".into()],
        step_texts: vec!["Collect figures".into(), "Write the summary".into()],
        requirement_list: vec![Requirement {
            entry_label: "Read the CRM".into(),
            permissions_link: true,
        }],
        usage_log: vec![SkillUsage {
            task_name: "Monday report".into(),
            occurred_at: 0,
        }],
        daily_run_counts: vec![1, 0, 2, 3, 1, 0, 2, 2, 4, 1, 0, 3, 2, 1],
    }
}

fn demo_skill(
    id: &'static str,
    name: &'static str,
    category: &'static str,
    installed: bool,
    source: SkillSource,
    author: Option<&'static str>,
) -> SkillRecord {
    let mut record = skill(id, name, installed, source);
    record.category_name = category.into();
    record.author_name = author.map(str::to_string);
    record
}

#[component]
pub fn AgentSkillLibraryDemo() -> Element {
    let mut skills = vec![
        demo_skill(
            "w",
            "Weekly report",
            "Ops",
            true,
            SkillSource::BuiltIn,
            None,
        ),
        demo_skill(
            "c",
            "Customer digest",
            "Support",
            true,
            SkillSource::Own,
            None,
        ),
        demo_skill(
            "d",
            "Invoice check",
            "Finance",
            true,
            SkillSource::Community,
            Some("@lin"),
        ),
        demo_skill(
            "e",
            "Lead scoring",
            "Sales",
            true,
            SkillSource::BuiltIn,
            None,
        ),
        demo_skill(
            "f",
            "Refund triage",
            "Support",
            true,
            SkillSource::Own,
            None,
        ),
        demo_skill(
            "g",
            "Board pack",
            "Finance",
            true,
            SkillSource::BuiltIn,
            None,
        ),
        demo_skill(
            "h",
            "Competitor brief",
            "Research",
            true,
            SkillSource::Community,
            Some("@research_crew"),
        ),
        demo_skill(
            "i",
            "Expense sort",
            "Finance",
            true,
            SkillSource::BuiltIn,
            None,
        ),
        demo_skill(
            "j",
            "Meeting notes",
            "Ops",
            true,
            SkillSource::BuiltIn,
            None,
        ),
        demo_skill(
            "k",
            "Churn alert",
            "Sales",
            false,
            SkillSource::Community,
            Some("@sales_ops"),
        ),
        demo_skill(
            "l",
            "Ticket macros",
            "Support",
            false,
            SkillSource::BuiltIn,
            None,
        ),
        demo_skill(
            "m",
            "Forecast sheet",
            "Finance",
            false,
            SkillSource::Community,
            Some("@cfo_kit"),
        ),
        demo_skill(
            "n",
            "Survey readout",
            "Research",
            false,
            SkillSource::BuiltIn,
            None,
        ),
        demo_skill(
            "o",
            "Onboarding email",
            "Sales",
            false,
            SkillSource::Community,
            Some("@growth"),
        ),
        demo_skill(
            "p",
            "Stand-up summary",
            "Ops",
            false,
            SkillSource::BuiltIn,
            None,
        ),
    ];
    skills[7].is_enabled = false;
    skills[1].trigger_phrases = vec![
        "customer asks for a digest".into(),
        "weekly customer summary".into(),
    ];
    skills[1].step_texts = vec![
        "Collect the week's tickets".into(),
        "Group them by account".into(),
        "Write the digest".into(),
    ];
    skills[1].requirement_list = vec![
        Requirement {
            entry_label: "Read the ticket queue".into(),
            permissions_link: true,
        },
        Requirement {
            entry_label: "Send mail to the team".into(),
            permissions_link: true,
        },
    ];
    skills[1].usage_log = vec![
        SkillUsage {
            task_name: "Monday digest".into(),
            occurred_at: 0,
        },
        SkillUsage {
            task_name: "Friday digest".into(),
            occurred_at: 0,
        },
    ];
    let mut last = use_signal(|| "no callback yet".to_string());
    rsx! {
        Item { slug: "agent-skill-library", name: "AgentSkillLibrary",
            div { style: "height: 720px; overflow: auto;",
                AgentSkillLibrary {
                    skill_records: skills,
                    initial_skill_id: Some("c".to_string()),
                    category_names: vec!["Ops".to_string(), "Sales".to_string(), "Support".to_string(), "Finance".to_string(), "Research".to_string()],
                    on_install: move |id: String| last.set(format!("install {id}")),
                    on_toggle: move |(id, on): (String, bool)| last.set(format!("toggle {id} {on}")),
                    on_remove: move |id: String| last.set(format!("remove {id}")),
                    on_create: move |skill: NewSkill| last.set(format!("create {} in {}", skill.entry_name, skill.category_name)),
                    on_select: move |id: String| last.set(format!("select {id}")),
                    on_navigate: move |target: String| last.set(format!("navigate {target}")),
                }
            }
            div { class: "gl-out", "data-out": "agent-skill-library", "{last()}" }
        }
        Item { slug: "agent-skill-library-empty", name: "AgentSkillLibrary (empty)",
            div { style: "height: 640px; overflow: auto;",
                AgentSkillLibrary { is_empty: true, category_names: vec!["Ops".to_string()] }
            }
        }
        Item { slug: "agent-skill-library-loading", name: "AgentSkillLibrary (loading)",
            div { style: "height: 640px; overflow: auto;",
                AgentSkillLibrary { is_loading: true }
            }
        }
    }
}
