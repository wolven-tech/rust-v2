use crate::kit::Item;
use crate::kit::screens::{Mode, ModePick};
use dioxus::prelude::*;
use rv2_kit::screens::connected_apps_catalogue::{App, ConnectedAppsCatalogue};

#[component]
pub fn ConnectedAppsCatalogueDemo() -> Element {
    let mode = use_signal(|| Mode::Data);
    let mut last = use_signal(|| "no action yet".to_string());
    let loading = mode() == Mode::Loading;
    let empty = mode() == Mode::Empty;
    let app =
        |id: &str, name: &str, category: &str, summary: &str, connected: bool, popular: bool| App {
            id: id.into(),
            name: name.into(),
            summary: summary.into(),
            category: category.into(),
            connected,
            popular,
            logo_url: None,
            bundle: Vec::new(),
        };
    let docs = "Documents and design";
    let comms = "Communication";
    let sched = "Scheduling and analytics";
    let data = "Data and payments";
    rsx! {
        Item { slug: "connected-apps-catalogue", name: "ConnectedAppsCatalogue",
            ModePick { slug: "connected-apps-catalogue", mode, last: last() }
            div { style: "height: 760px; overflow: hidden; border: 1px solid var(--kit-rule-soft);",
                ConnectedAppsCatalogue {
                    is_loading: loading,
                    is_empty: empty,
                    categories: vec![docs.into(), comms.into(), sched.into(), data.into()],
                    apps: vec![
                        app("slack", "Slack", comms, "Post updates and read team threads.", true, true),
                        app("drive", "Google Drive", docs, "Open and share team files.", true, true),
                        app("gmail", "Gmail", comms, "Read and send email from the assistant.", false, true),
                        app("stripe", "Stripe", data, "Read payments, refunds and payouts.", false, true),
                        app("notion", "Notion", docs, "Search and update pages and databases.", true, false),
                        App { bundle: vec!["Word".into(), "Excel".into(), "PowerPoint".into()], ..app("office", "Office suite", docs, "Documents, sheets and slides.", false, false) },
                        app("figma", "Figma", docs, "Read frames and design comments.", false, false),
                        app("dropbox", "Dropbox", docs, "Find and open shared folders.", false, false),
                        app("zoom", "Zoom", comms, "Start meetings and read recordings.", true, false),
                        app("teams", "Microsoft Teams", comms, "Post to channels and read messages.", false, false),
                        app("intercom", "Intercom", comms, "Read support conversations.", false, false),
                        app("mailchimp", "Mailchimp", comms, "Read campaign results.", false, false),
                        App { bundle: vec!["Google Calendar".into(), "Outlook Calendar".into()], ..app("calendars", "Calendars", sched, "Check availability across calendars.", false, false) },
                        app("looker", "Looker Studio", sched, "Read dashboards and report figures.", true, false),
                        app("xero", "Xero", data, "Read invoices and bank lines.", false, false),
                        app("plaid", "Plaid", data, "Read linked bank balances.", false, false),
                    ],
                    on_connect: move |id: String| last.set(format!("connect {id}")),
                    on_disconnect: move |id: String| last.set(format!("disconnect {id}")),
                    on_request: move |(id, note): (String, String)| last.set(format!("request {id}: {note}")),
                    on_open_app: move |id: String| last.set(format!("open {id}")),
                }
            }
        }
    }
}
