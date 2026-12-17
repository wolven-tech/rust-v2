use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::blocks::integration_catalog::{
    CategoryOption, Integration, IntegrationCatalog, category_total, connected_count,
    filter_integrations,
};

fn integration(id: &str, name: &str, categories: &[&str], connected: bool) -> Integration {
    Integration {
        id: id.into(),
        name: name.into(),
        vendor: "Vendor".into(),
        description: "Description".into(),
        category_ids: categories.iter().map(|c| c.to_string()).collect(),
        connected,
        logo: rsx! { span { "L" } },
        badges: vec![],
        error: None,
    }
}

#[test]
fn integration_catalog_at_rest_counts_essentials_and_discovers_the_rest() {
    fn app() -> Element {
        let mut items: Vec<Integration> = (0..8)
            .map(|i| {
                integration(
                    &format!("e{i}"),
                    &format!("Essential {i}"),
                    &["crm"],
                    i == 0,
                )
            })
            .collect();
        items.extend((0..14).map(|i| {
            integration(
                &format!("x{i}"),
                &format!("Extra {i}"),
                &["analytics"],
                false,
            )
        }));
        rsx! {
            IntegrationCatalog {
                integrations: items,
                categories: vec![CategoryOption { id: "analytics".into(), label: "Analytics".into() }],
                featured_ids: (0..8).map(|i| format!("e{i}")).collect(),
            }
        }
    }
    let html = render(app);
    assert!(html.contains("1 connected"));
    assert!(html.contains("Essentials"));
    assert!(html.contains("All apps"));
    assert!(html.contains("Discover more"));
    assert!(html.contains("+14 apps"));
    assert_eq!(
        html.matches("kit-catalog__card\"").count(),
        8,
        "eight essential cards"
    );
    assert!(html.contains("By Vendor"));
    assert!(html.contains("aria-label=\"Verified\""));
}

fn catalog_app() -> Element {
    use rv2_kit::blocks::integration_catalog::{CategoryOption, Integration, IntegrationCatalog};
    let integrations = vec![Integration {
        id: "slack".into(),
        name: "Slack".into(),
        vendor: "Slack".into(),
        description: "Team chat".into(),
        category_ids: vec!["chat".into()],
        connected: true,
        logo: rsx! { span {} },
        badges: vec![],
        error: None,
    }];
    rsx! {
        IntegrationCatalog {
            integrations,
            categories: vec![CategoryOption { id: "chat".into(), label: "Chat".into() }],
            featured_ids: vec!["slack".into()],
        }
    }
}

#[test]
fn catalog_counts_connected_tools_and_marks_the_selected_category() {
    let html = render(catalog_app);
    assert!(html.contains("1 connected"));
    assert!(html.contains("aria-pressed=\"true\""));
    assert!(html.contains("aria-label=\"Slack\""));
}

#[test]
fn catalog_category_strip_scrolls_alone_with_edge_cues_and_dark_card_edges() {
    let css = include_str!("../../assets/integration-catalog.css");
    assert!(css.contains("overflow-x: auto"));
    assert!(css.contains("linear-gradient(to right, var(--kit-ground) 30%, transparent) left center / 24px 100% no-repeat local"));
    assert!(css.contains("[data-theme=\"dark\"] .kit-catalog"));
    assert!(css.contains("--kit-cat-edge: color-mix"));
}

fn integ(id: &str, name: &str, cats: &[&str], connected: bool) -> Integration {
    Integration {
        id: id.into(),
        name: name.into(),
        vendor: "v".into(),
        description: "desc".into(),
        category_ids: cats.iter().map(|c| c.to_string()).collect(),
        connected,
        logo: rsx_empty(),
        badges: vec![],
        error: None,
    }
}

fn rsx_empty() -> Element {
    rsx! { span {} }
}

#[test]
fn catalog_search_narrows_and_counts() {
    let items = vec![
        integ("slack", "Slack", &["chat"], true),
        integ("gcal", "Calendar", &["calendar"], false),
    ];
    let featured = vec!["slack".to_string()];
    assert_eq!(
        filter_integrations(&items, "all", &featured, "cal", &[]).len(),
        1
    );
    assert_eq!(
        filter_integrations(&items, "featured", &featured, "", &[]).len(),
        1
    );
    assert_eq!(category_total(&items, "chat", &featured), 1);
    assert_eq!(connected_count(&items), 1);
}

#[test]
fn ssr_catalog_connect_and_connected_badge() {
    use rv2_kit::blocks::integration_catalog::IntegrationCatalog;
    fn app() -> Element {
        rsx! {
            IntegrationCatalog {
                integrations: vec![integ("slack", "Slack", &["chat"], true), integ("gcal", "Calendar", &["calendar"], false)],
                categories: vec![],
                featured_ids: vec!["slack".into(), "gcal".into()],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("Connected"));
    assert!(html.contains(">Connect<"));
    assert!(html.contains("aria-label=\"Search integrations\""));
}

#[test]
fn ssr_catalog_connecting_region_exists_before_and_during_connect() {
    use rv2_kit::blocks::integration_catalog::IntegrationCatalog;
    fn idle() -> Element {
        rsx! {
            IntegrationCatalog {
                integrations: vec![integ("gcal", "Calendar", &["calendar"], false)],
                categories: vec![],
                featured_ids: vec!["gcal".into()],
            }
        }
    }
    fn pending() -> Element {
        rsx! {
            IntegrationCatalog {
                integrations: vec![integ("gcal", "Calendar", &["calendar"], false)],
                categories: vec![],
                featured_ids: vec!["gcal".into()],
                pending_id: Some("gcal".to_string()),
            }
        }
    }
    let idle_html = render(idle);
    assert!(idle_html.contains("role=\"status\""));
    assert!(!idle_html.contains("Connecting Calendar"));
    let pending_html = render(pending);
    assert!(pending_html.contains("Connecting Calendar"));
    assert!(pending_html.contains("Connecting…"));
}
