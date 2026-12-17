use crate::kit::blocks::MIN;
use crate::kit::{Item, NOW_MS, gallery_now};
use dioxus::prelude::*;

#[component]
pub fn WorkspaceItem() -> Element {
    use rv2_kit::blocks::client_workspace::*;
    let mut section = use_signal(|| "context".to_string());
    let mut kind = use_signal(|| None::<ItemKind>);
    const DAY: u64 = 24 * 60 * MIN;
    let items = vec![
        TimelineItem {
            id: "n1".into(),
            kind: ItemKind::Note,
            author: "Ana Ruiz".into(),
            at_ms: NOW_MS - 40 * MIN,
            title: None,
            text: "Bank lines for March are in; the Q3 cash report needs a new total.".into(),
            references: vec![Reference {
                label: "Q3 cash report".into(),
                target: "r1".into(),
            }],
        },
        TimelineItem {
            id: "r1".into(),
            kind: ItemKind::Report,
            author: "Ben Koch".into(),
            at_ms: NOW_MS - DAY,
            title: Some("Q3 cash report".into()),
            text: "Cash runway is 14 months at current spend.".into(),
            references: vec![],
        },
        TimelineItem {
            id: "f1".into(),
            kind: ItemKind::File,
            author: "Ana Ruiz".into(),
            at_ms: NOW_MS - 2 * DAY,
            title: None,
            text: "March export and bank statement.".into(),
            references: vec![
                Reference {
                    label: "march-export.csv".into(),
                    target: "file-1".into(),
                },
                Reference {
                    label: "bank-statement.pdf".into(),
                    target: "file-2".into(),
                },
            ],
        },
        TimelineItem {
            id: "n2".into(),
            kind: ItemKind::Note,
            author: "Ben Koch".into(),
            at_ms: NOW_MS - 4 * DAY,
            title: None,
            text: "Payment terms agreed; see the renewal terms.".into(),
            references: vec![Reference {
                label: "Renewal terms".into(),
                target: "r2".into(),
            }],
        },
        TimelineItem {
            id: "a1".into(),
            kind: ItemKind::App,
            author: "".into(),
            at_ms: NOW_MS - 7 * DAY,
            title: None,
            text: "Connected ledger app".into(),
            references: vec![],
        },
    ];
    let globex = vec![TimelineItem {
        id: "x1".into(),
        kind: ItemKind::Report,
        author: "Lee".into(),
        at_ms: NOW_MS - 30 * MIN,
        title: Some("Pipeline review".into()),
        text: "Two renewals slip into Q1.".into(),
        references: vec![],
    }];
    let mut client = use_signal(|| "acme".to_string());
    let mut items_by_client = use_signal(|| {
        std::collections::BTreeMap::from([
            ("acme".to_string(), items.clone()),
            ("globex".to_string(), globex),
        ])
    });
    let (ws_id, ws_name, ws_meta, cards) = if client() == "globex" {
        (
            "globex",
            "Globex",
            vec!["Project".to_string(), "USD".to_string()],
            vec![StatCard {
                id: "pipe".into(),
                label: "Pipeline".into(),
                value: "$1.2M".into(),
                delta_percent: Some(3.1),
                series: vec![1.0, 1.1, 1.3, 1.2, 1.4],
            }],
        )
    } else {
        (
            "acme",
            "Larch & Co Ltd",
            vec![
                "Berlin".to_string(),
                "EUR".to_string(),
                "year closes 31 Dec".to_string(),
            ],
            vec![
                StatCard {
                    id: "receivables".into(),
                    label: "Receivables".into(),
                    value: "€48.2k".into(),
                    delta_percent: Some(4.2),
                    series: vec![41.0, 43.5, 42.0, 45.5, 47.0, 48.2],
                },
                StatCard {
                    id: "bank".into(),
                    label: "Bank balance".into(),
                    value: "€612k".into(),
                    delta_percent: Some(-1.8),
                    series: vec![640.0, 628.0, 634.0, 620.0, 615.0, 612.0],
                },
                StatCard {
                    id: "margin".into(),
                    label: "Gross margin".into(),
                    value: "64.1%".into(),
                    delta_percent: Some(0.9),
                    series: vec![62.8, 63.1, 63.0, 63.6, 63.9, 64.1],
                },
                StatCard {
                    id: "burn".into(),
                    label: "Monthly burn".into(),
                    value: "€36.0k".into(),
                    delta_percent: Some(-3.1),
                    series: vec![38.5, 37.9, 37.2, 37.6, 36.8, 36.0],
                },
            ],
        )
    };
    rsx! {
        Item { slug: "client-workspace", name: "ClientWorkspace",
            ClientWorkspace {
                workspace: WorkspaceInfo { id: ws_id.into(), name: ws_name.into(), meta: ws_meta, synced_at_ms: NOW_MS - 3 * MIN },
                workspace_options: vec![WorkspaceOption { id: "acme".into(), name: "Larch & Co Ltd".into() }, WorkspaceOption { id: "globex".into(), name: "Globex".into() }],
                stat_cards: cards,
                sections: vec![
                    WorkspaceSection { id: "context".into(), label: "Context".into(), count: None },
                    WorkspaceSection { id: "reports".into(), label: "Reports".into(), count: None },
                    WorkspaceSection { id: "financials".into(), label: "Financials".into(), count: None },
                    WorkspaceSection { id: "settings".into(), label: "Settings".into(), count: None },
                ],
                active_section: section(),
                on_section_change: move |s: String| section.set(s),
                timeline_items: items_by_client().get(&client()).cloned().unwrap_or_default(),
                kind_options: ItemKind::ALL.to_vec(),
                selected_kind: kind(),
                on_kind_change: move |k: Option<ItemKind>| kind.set(k),
                now_ms: gallery_now(),
                on_switch_workspace: move |id: String| client.set(id),
                on_submit_note: move |note: NoteSubmit| {
                    let key = client();
                    let mut map = items_by_client.write();
                    let list = map.entry(key).or_default();
                    let next = list.len();
                    list.push(TimelineItem {
                        id: format!("s{next}"),
                        kind: ItemKind::Note,
                        author: "You".into(),
                        at_ms: gallery_now(),
                        title: None,
                        text: note.text,
                        references: note.references,
                    });
                },
            }
        }
    }
}
