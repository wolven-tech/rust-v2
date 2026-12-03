use dioxus::prelude::*;
use rv2_ui::{
    ArticleSection, ArticleTemplate, CompareRow, ComparisonTemplate, DirectoryEntry,
    DirectoryTemplate, LinkButton, Step, ToolTemplate,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn article_includes_product_owned_placements_and_escaped_content() {
    let html = render(|| {
        rsx! {
            ArticleTemplate {
                title: "Guide", summary: "A summary",
                sections: vec![ArticleSection { heading: "First".into(), paragraphs: vec!["<script>unsafe</script>".into()] }],
                ad: rsx! { div { "Ad slot" } }, affiliate: rsx! { div { "Partner slot" } },
            }
        }
    });
    assert!(
        html.contains("Ad slot") && html.contains("Partner slot"),
        "{html}"
    );
    assert!(!html.contains("<script>unsafe</script>"), "{html}");
    assert!(html.contains("&#60;script&#62;"), "{html}");
}

#[test]
fn comparison_directory_and_tool_render_their_data_and_action() {
    let html = render(|| {
        rsx! {
            ComparisonTemplate { title: "Compare", summary: "Summary", columns: vec!["Feature".into(), "A".into(), "B".into()], rows: vec![CompareRow::new("Price", vec!["£1".into(), "£2".into()])] }
            DirectoryTemplate { title: "Directory", summary: "Summary", entries: vec![DirectoryEntry { title: "Listing".into(), description: "Details".into(), href: "/listing".into() }] }
            ToolTemplate { title: "Tool", summary: "Summary", steps: vec![Step::new("Enter", "Details")], action: rsx! { LinkButton { href: "/login", "Start" } } }
        }
    });
    assert!(
        html.contains("<table") && html.contains("Price") && html.contains("£2"),
        "{html}"
    );
    assert!(
        html.contains("Listing") && html.contains(r#"href="/listing""#),
        "{html}"
    );
    assert!(
        html.contains("Tool") && html.contains(r#"href="/login""#),
        "{html}"
    );
}

#[test]
fn directory_does_not_turn_untrusted_script_urls_into_links() {
    let html = render(|| {
        rsx! {
            DirectoryTemplate {
                title: "Directory", summary: "Summary",
                entries: vec![
                    DirectoryEntry { title: "Bad".into(), description: "Details".into(), href: "javascript:alert(1)".into() },
                    DirectoryEntry { title: "External".into(), description: "Details".into(), href: "//evil.example".into() },
                ],
            }
        }
    });
    assert!(!html.contains("href="), "{html}");
    assert!(html.contains("Bad") && html.contains("External"), "{html}");
}
