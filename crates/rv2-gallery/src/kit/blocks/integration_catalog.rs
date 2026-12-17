use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn CatalogItem() -> Element {
    use rv2_kit::blocks::integration_catalog::*;
    let mut search = use_signal(String::new);
    let mut connected = use_signal(|| vec!["chatroom".to_string()]);
    let mut pending = use_signal(|| None::<String>);
    let mk = |id: &str, name: &str, vendor: &str, desc: &str, cats: &[&str], badges: &[&str]| {
        Integration {
            id: id.into(),
            name: name.into(),
            vendor: vendor.into(),
            description: desc.into(),
            category_ids: cats.iter().map(|c| c.to_string()).collect(),
            connected: connected().iter().any(|c| c == id),
            logo: rsx! { span { "{name.chars().next().unwrap_or('?')}" } },
            badges: badges.iter().map(|b| b.to_string()).collect(),
            error: None,
        }
    };
    let items = vec![
        mk(
            "chatroom",
            "Chatroom",
            "Ardent",
            "Get alerts in your channels and reply without leaving the thread.",
            &["communication"],
            &[],
        ),
        mk(
            "docs",
            "Docs hub",
            "Quillo",
            "Turn records into pages and keep project notes in step.",
            &["docs"],
            &[],
        ),
        mk(
            "tracker",
            "Tracker",
            "Brightline",
            "Turn customer feedback into work items and follow them to release.",
            &["product"],
            &[],
        ),
        mk(
            "design",
            "Design board",
            "Kestrel",
            "Preview mockups inline and pin each frame to its ticket.",
            &["design"],
            &[],
        ),
        mk(
            "codehost",
            "Code host",
            "Halden",
            "Link changes and show build status beside each task.",
            &["development"],
            &[],
        ),
        mk(
            "payments",
            "Payments",
            "Oriel",
            "Sync customers, invoices and renewals as they change.",
            &["billing"],
            &[],
        ),
        mk(
            "automation",
            "Automation hub",
            "Veyra",
            "Connect thousands of apps with no-code triggers.",
            &["automation"],
            &[],
        ),
        mk(
            "contacts",
            "Contacts",
            "Lumen",
            "Keep people and companies matched across both tools.",
            &["crm"],
            &[],
        ),
        mk(
            "metrics",
            "Metrics Lab",
            "Fenwick",
            "Chart product usage by team and by week.",
            &["analytics"],
            &[],
        ),
        mk(
            "pulse",
            "Pulse Board",
            "Garnet",
            "Watch key numbers update live on one shared page.",
            &["analytics"],
            &[],
        ),
        mk(
            "funnel",
            "Funnel Map",
            "Ostrava",
            "See where visitors drop out between two steps.",
            &["analytics", "product"],
            &[],
        ),
        mk(
            "relay",
            "Relay Hub",
            "Tallow",
            "Forward messages between tools and keep replies in one place.",
            &["communication", "scheduling"],
            &[],
        ),
        mk(
            "notify",
            "Notify Hub",
            "Brook",
            "Send alerts to the right people on their preferred channel.",
            &["communication"],
            &[],
        ),
        mk(
            "thread",
            "Thread Notes",
            "Marlow",
            "Turn long threads into a shared summary every morning.",
            &["communication"],
            &[],
        ),
        mk(
            "pager",
            "Pager Bridge",
            "Quarry",
            "Escalate urgent messages to on-call staff by phone.",
            &["communication", "scheduling"],
            &[],
        ),
        mk(
            "slots",
            "Slot Booker",
            "Heron",
            "Let customers book times that match your team's calendars.",
            &["scheduling"],
            &["Free"],
        ),
        mk(
            "leads",
            "Lead Kit",
            "Vesper",
            "Capture new leads from forms and assign them automatically.",
            &["crm"],
            &[],
        ),
        mk(
            "deals",
            "Deal Tracker",
            "Cobalt",
            "Follow deals through each stage and forecast revenue.",
            &["crm", "billing"],
            &[],
        ),
        mk(
            "mockups",
            "Mock Tool",
            "Pale",
            "Sketch screens together and share a live prototype link.",
            &["design"],
            &[],
        ),
        mk(
            "builds",
            "Build Runner",
            "Anvil",
            "Run tests on every change and report results in the review.",
            &["development"],
            &["Team"],
        ),
        mk(
            "packages",
            "Package Hub",
            "Lattice",
            "Publish builds and keep versioned files in one library.",
            &["development", "storage"],
            &[],
        ),
        mk(
            "vault",
            "Drive Vault",
            "Sable",
            "Store large files with access rules and version history.",
            &["storage", "development"],
            &[],
        ),
    ];
    rsx! {
        Item { slug: "integration-catalog", name: "IntegrationCatalog",
            IntegrationCatalog {
                integrations: items,
                categories: [
                    ("analytics", "Analytics"), ("automation", "Automation"), ("billing", "Billing"),
                    ("communication", "Communication"), ("crm", "CRM"), ("design", "Design"),
                    ("development", "Development"), ("docs", "Docs"), ("product", "Product"),
                    ("scheduling", "Scheduling"), ("storage", "Storage"),
                ].into_iter().map(|(id, label)| CategoryOption { id: id.into(), label: label.into() }).collect::<Vec<_>>(),
                featured_ids: vec!["chatroom".into(), "docs".into(), "tracker".into(), "design".into(), "codehost".into(), "payments".into(), "automation".into(), "contacts".into()],
                read_more_href: "#".to_string(),
                pending_id: pending(),
                on_connect: move |id: String| {
                    pending.set(Some(id.clone()));
                    spawn(async move {
                        let _ = document::eval("await new Promise((resolve) => setTimeout(resolve, 1600)); return true;").await;
                        connected.with_mut(|c| c.push(id));
                        pending.set(None);
                    });
                },
                on_disconnect: move |id: String| connected.with_mut(|c| c.retain(|x| *x != id)),
                filter_options: vec![FilterOption { id: "Free".into(), label: "Free".into() }, FilterOption { id: "Team".into(), label: "Team plan".into() }],
                search_text: search(),
                on_search_change: move |s: String| search.set(s),
            }
        }
    }
}
