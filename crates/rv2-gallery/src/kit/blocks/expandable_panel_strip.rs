use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn StripItem() -> Element {
    use rv2_affect::button::{Button, ButtonSize, ButtonVariant};
    use rv2_kit::blocks::expandable_panel_strip::*;
    let mut open = use_signal(|| Some("renewal".to_string()));
    let preview = |title: &str| rsx! { div { style: "padding: 24px; font: 15px system-ui", "{title} preview" } };
    let sparkline = |points: &str| {
        rsx! {
            svg { width: "60", height: "20", view_box: "0 0 60 20", "aria-hidden": "true",
                polyline { points: "{points}", fill: "none", stroke: "currentColor", "stroke-width": "1.5" }
            }
        }
    };
    let renewal = rsx! {
        div { style: "display: grid; gap: 14px; padding: 18px",
            div { style: "display: flex; align-items: center; gap: 8px; flex-wrap: wrap",
                span { style: "width: 12px; height: 12px; border-radius: 3px; background: currentColor", "aria-hidden": "true" }
                span { style: "font-weight: 600", "Renewal watch" }
                Button { variant: ButtonVariant::Secondary, size: ButtonSize::Sm, label: "New agent", onclick: move |_| {} }
                span { style: "margin-left: auto; font-size: 12px", "SO" }
            }
            div { style: "display: grid; gap: 4px",
                h3 { style: "margin: 0; font-size: 20px", "Renewal watch" }
                p { style: "margin: 0; font-size: 13px", "Updated 3 min ago" }
                p { style: "margin: 0; font-size: 13px", "Starts when a plan has 30 days left · Owner Sam Ortega" }
            }
            div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(110px, 1fr)); gap: 8px",
                div { span { style: "display: block; font-size: 12px", "Runs" } strong { "126" } {sparkline("0,15 12,12 24,13 36,8 48,9 60,4")} }
                div { span { style: "display: block; font-size: 12px", "Success" } strong { "94%" } {sparkline("0,8 12,9 24,6 36,7 48,4 60,5")} }
                div { span { style: "display: block; font-size: 12px", "Hours saved" } strong { "2.8" } {sparkline("0,16 12,13 24,12 36,9 48,7 60,6")} }
                div { span { style: "display: block; font-size: 12px", "Escalated" } strong { "9" } {sparkline("0,5 12,8 24,6 36,11 48,10 60,14")} }
            }
            div { role: "tablist", "aria-label": "Agent sections", style: "display: flex; gap: 6px; flex-wrap: wrap",
                button { role: "tab", "aria-selected": "true", "Context" }
                button { role: "tab", "aria-selected": "false", "Steps" }
                button { role: "tab", "aria-selected": "false", "Tools" }
                button { role: "tab", "aria-selected": "false", "Limits" }
            }
            section { style: "display: grid; gap: 8px",
                h4 { style: "margin: 0; font-size: 15px", "Agent context" }
                p { style: "margin: 0; font-size: 13px", "Rules and facts the agent reads before each run." }
                div { style: "display: flex; gap: 8px; flex-wrap: wrap",
                    input { r#type: "search", "aria-label": "Search context", placeholder: "Search context", style: "flex: 1 1 180px; min-width: 0" }
                    Button { variant: ButtonVariant::Secondary, size: ButtonSize::Sm, label: "Filter", onclick: move |_| {} }
                }
                div { style: "display: grid; gap: 6px",
                    p { style: "margin: 0; font-size: 13px", strong { "SO " } "Renewals above the plan threshold go to the account owner first." }
                    p { style: "margin: 0; font-size: 13px", strong { "PN " } "Sam added the regional price list on 2 Nov." }
                }
                div { style: "display: flex; gap: 8px; flex-wrap: wrap",
                    input { r#type: "text", "aria-label": "New context", placeholder: "Add a note", style: "flex: 1 1 180px; min-width: 0" }
                    Button { variant: ButtonVariant::Primary, size: ButtonSize::Sm, label: "Add context", onclick: move |_| {} }
                }
            }
        }
    };
    let panels = vec![
        StripPanel {
            id: "triage".into(),
            title: "Ticket triage".into(),
            caption: "Sorts new tickets by urgency and routes them.".into(),
            preview: preview("Ticket triage"),
        },
        StripPanel {
            id: "leads".into(),
            title: "Lead finder".into(),
            caption: "Finds accounts that match the ideal customer profile.".into(),
            preview: preview("Lead finder"),
        },
        StripPanel {
            id: "notes".into(),
            title: "Call notes".into(),
            caption: "Writes a summary after each sales call.".into(),
            preview: preview("Call notes"),
        },
        StripPanel {
            id: "renewal".into(),
            title: "Renewal watch".into(),
            caption: "Flags quiet accounts before their contract ends and drafts the first call."
                .into(),
            preview: renewal,
        },
        StripPanel {
            id: "onboarding".into(),
            title: "Onboarding guide".into(),
            caption: "Walks new customers through setup, step by step.".into(),
            preview: preview("Onboarding guide"),
        },
        StripPanel {
            id: "copy".into(),
            title: "Copy check".into(),
            caption: "Checks product copy against the style guide.".into(),
            preview: preview("Copy check"),
        },
        StripPanel {
            id: "changelog".into(),
            title: "Changelog writer".into(),
            caption: "Drafts release notes from merged changes.".into(),
            preview: preview("Changelog writer"),
        },
    ];
    rsx! {
        Item { slug: "expandable-panel-strip", name: "ExpandablePanelStrip",
            ExpandablePanelStrip {
                panels: panels,
                heading: "Specialist agents, one at a time".to_string(),
                intro: "Each agent has its own steps, tools and limits.".to_string(),
                open_id: open(),
                on_open_change: move |id: Option<String>| open.set(id),
                preview_label: "Agent",
            }
        }
    }
}
