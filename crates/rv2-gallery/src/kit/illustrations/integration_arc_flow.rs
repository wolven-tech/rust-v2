use crate::kit::Item;
use crate::kit::illustrations::glyph;
use dioxus::prelude::*;

#[component]
pub fn ArcDemo() -> Element {
    use rv2_kit::illustrations::integration_arc_flow::{
        Hub, Integration, IntegrationArcFlow, IntegrationStatus,
    };
    let mut paused = use_signal(Vec::<String>::new);
    let status = |id: &str| {
        if paused().iter().any(|p| p == id) {
            IntegrationStatus::Paused
        } else {
            IntegrationStatus::Live
        }
    };
    let item = |id: &str, label: &str| Integration {
        id: id.to_string(),
        label: label.to_string(),
        status: status(id),
        logo: Some(glyph()),
    };
    let integrations = vec![
        item("helpdesk", "Helpdesk"),
        item("warehouse", "Warehouse"),
        item("chat", "Chat"),
        item("tracker", "Tracker"),
        item("payments", "Payments"),
    ];
    let hub = || Hub {
        title: "Analysis hub".to_string(),
        subtitle: "Every source in one view".to_string(),
    };
    rsx! {
        Item { slug: "integration-arc-flow", name: "IntegrationArcFlow",
            IntegrationArcFlow {
                hub: hub(),
                integrations: integrations.clone(),
                on_toggle: move |id: String| {
                    paused.with_mut(|list| {
                        if let Some(at) = list.iter().position(|p| *p == id) {
                            list.remove(at);
                        } else {
                            list.push(id);
                        }
                    });
                },
            }
        }
    }
}
