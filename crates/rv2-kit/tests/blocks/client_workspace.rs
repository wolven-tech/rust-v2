use crate::common::render;
use crate::{MIN, NOW, item};
use dioxus::prelude::*;
use rv2_kit::blocks::client_workspace::{
    ItemKind, Reference, insert_reference, mention_matches, note_references, relative_age,
    visible_items,
};

fn workspace_app() -> Element {
    use rv2_kit::blocks::client_workspace::{
        ClientWorkspace, StatCard, TimelineItem, WorkspaceInfo, WorkspaceOption, WorkspaceSection,
    };
    let stat = |id: &str, label: &str| StatCard {
        id: id.into(),
        label: label.into(),
        value: "€1".into(),
        delta_percent: Some(1.0),
        series: vec![1.0, 2.0, 3.0],
    };
    rsx! {
        ClientWorkspace {
            workspace: WorkspaceInfo {
                id: "acme".into(),
                name: "Larch & Co Ltd".into(),
                meta: vec!["Berlin".into(), "EUR".into()],
                synced_at_ms: NOW - 3 * MIN,
            },
            workspace_options: vec![WorkspaceOption { id: "acme".into(), name: "Larch & Co Ltd".into() }],
            stat_cards: vec![
                stat("receivables", "Receivables"),
                stat("bank", "Bank balance"),
                stat("margin", "Gross margin"),
                stat("burn", "Monthly burn"),
                stat("extra", "Dropped"),
            ],
            sections: vec![
                WorkspaceSection { id: "context".into(), label: "Context".into(), count: None },
                WorkspaceSection { id: "reports".into(), label: "Reports".into(), count: None },
                WorkspaceSection { id: "financials".into(), label: "Financials".into(), count: None },
                WorkspaceSection { id: "settings".into(), label: "Settings".into(), count: None },
            ],
            timeline_items: vec![
                TimelineItem {
                    id: "n1".into(),
                    kind: ItemKind::Note,
                    author: "Ana Ruiz".into(),
                    at_ms: NOW - 40 * MIN,
                    title: None,
                    text: "Bank lines are in.".into(),
                    references: vec![Reference { label: "Q3 cash report".into(), target: "r1".into() }],
                },
                TimelineItem {
                    id: "a1".into(),
                    kind: ItemKind::App,
                    author: String::new(),
                    at_ms: NOW - 7 * 24 * 60 * MIN,
                    title: None,
                    text: "Connected ledger app".into(),
                    references: vec![],
                },
            ],
            kind_options: ItemKind::ALL.to_vec(),
            now_ms: NOW,
        }
    }
}

#[test]
fn client_workspace_at_rest_shows_at_most_four_stat_cards() {
    let html = render(workspace_app);
    assert_eq!(html.matches("class=\"kit-ws__stat\"").count(), 4);
    assert!(!html.contains("Dropped"));
}

#[test]
fn client_workspace_section_tabs_read_in_order_with_context_selected() {
    let html = render(workspace_app);
    let at = |word: &str| {
        html.find(&format!(">{word}<"))
            .unwrap_or_else(|| panic!("{word} tab missing"))
    };
    assert!(at("Context") < at("Reports"));
    assert!(at("Reports") < at("Financials"));
    assert!(at("Financials") < at("Settings"));
    assert_eq!(html.matches("aria-selected=\"true\"").count(), 1);
}

#[test]
fn client_workspace_timeline_ends_with_a_connected_app_line_and_a_composer_avatar() {
    let html = render(workspace_app);
    assert!(html.contains("data-kind=\"app\""));
    assert!(html.contains("Connected ledger app"));
    assert!(html.contains("kit-ws__compose-row"));
    assert!(html.contains("kit-ws__app-mark"));
    assert!(html.contains("Switch client"));
    assert!(
        html.contains("Co Ltd"),
        "the workspace name heads the header"
    );
}

#[test]
fn workspace_kind_and_search_must_both_match() {
    let items = vec![
        item("1", ItemKind::Note, "renewal call", 1, vec![]),
        item("2", ItemKind::Goal, "renewal goal", 3, vec![]),
        item(
            "3",
            ItemKind::Note,
            "budget",
            2,
            vec![Reference {
                label: "renewal deck".into(),
                target: "d".into(),
            }],
        ),
    ];
    let both = visible_items(&items, Some(ItemKind::Note), "renewal");
    assert_eq!(
        both.iter().map(|i| i.id.as_str()).collect::<Vec<_>>(),
        vec!["3", "1"]
    );
    assert_eq!(
        visible_items(&items, Some(ItemKind::Report), "renewal").len(),
        0
    );
    assert_eq!(relative_age(4 * 60_000), "4 min ago");
    assert_eq!(relative_age(0), "just now");
}

#[test]
fn workspace_mentions_only_suggest_reports() {
    let mut report = item("r", ItemKind::Report, "Q3 cash", 1, vec![]);
    report.title = Some("Q3 cash report".into());
    let items = vec![report, item("n", ItemKind::Note, "x", 2, vec![])];
    let found = mention_matches(&items, "see @Q3").unwrap_or_default();
    assert_eq!(found.len(), 1);
    assert_eq!(
        insert_reference("see @Q3", "Q3 cash report"),
        "see @Q3 cash report "
    );
}

#[test]
fn ssr_client_workspace_tabs_and_sync_status() {
    use rv2_kit::blocks::client_workspace::{ClientWorkspace, WorkspaceInfo, WorkspaceSection};
    fn app() -> Element {
        rsx! {
            ClientWorkspace {
                workspace: WorkspaceInfo { id: "a".into(), name: "Acme".into(), meta: vec![], synced_at_ms: 0 },
                workspace_options: vec![],
                stat_cards: vec![],
                sections: vec![WorkspaceSection { id: "context".into(), label: "Context".into(), count: None }],
                timeline_items: vec![],
                kind_options: vec![],
                now_ms: 120_000,
            }
        }
    }
    let html = render(app);
    assert!(html.contains("role=\"tablist\""));
    assert!(html.contains("Synced 2 min ago"));
    assert!(html.contains("Nothing here yet"));
}

#[test]
fn ssr_client_workspace_loading_shows_skeleton_regions() {
    use rv2_kit::blocks::client_workspace::{ClientWorkspace, WorkspaceInfo, WorkspaceSection};
    fn app() -> Element {
        rsx! {
            ClientWorkspace {
                workspace: WorkspaceInfo { id: "a".into(), name: "Acme".into(), meta: vec![], synced_at_ms: 0 },
                workspace_options: vec![],
                stat_cards: vec![],
                sections: vec![WorkspaceSection { id: "context".into(), label: "Context".into(), count: None }],
                timeline_items: vec![],
                kind_options: vec![],
                now_ms: 0,
                is_loading: true,
            }
        }
    }
    let html = render(app);
    assert!(html.contains("aria-label=\"Loading headline numbers\""));
    assert!(html.contains("aria-label=\"Loading timeline\""));
    assert!(html.contains("aria-busy=\"true\""));
    assert!(html.contains("Loading…"));
    assert!(!html.contains("Nothing here yet"));
}

#[test]
fn workspace_note_cites_the_report_each_at_word_names() {
    let mut report = item("r", ItemKind::Report, "Q3 cash", 1, vec![]);
    report.title = Some("Q3 cash report".into());
    let items = vec![item("n", ItemKind::Note, "Q3 notes", 2, vec![]), report];
    let refs = note_references(&items, "see @Q3 cash report today");
    assert_eq!(
        refs,
        vec![Reference {
            label: "Q3 cash report".into(),
            target: "r".into()
        }]
    );
}

#[test]
fn workspace_note_with_a_bare_at_sign_cites_nothing() {
    let mut report = item("r", ItemKind::Report, "Q3 cash", 1, vec![]);
    report.title = Some("Q3 cash report".into());
    assert!(note_references(&[report], "email me @ 5pm").is_empty());
}
