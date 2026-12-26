//! The sixteen sidebar blocks render, and an icon-collapsible block
//! reports its collapsed state.

use dioxus::prelude::*;
use rv2_shadcn::blocks::*;
use rv2_shadcn::components::sidebar::SidebarProvider;

/// A block's name and its app.
type Block = (&'static str, fn() -> Element);

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn every_sidebar_block_renders_a_sidebar() {
    let blocks: [Block; 16] = [
        ("sidebar-01", || rsx! { sidebar_01::Sidebar01 {} }),
        ("sidebar-02", || rsx! { sidebar_02::Sidebar02 {} }),
        ("sidebar-03", || rsx! { sidebar_03::Sidebar03 {} }),
        ("sidebar-04", || rsx! { sidebar_04::Sidebar04 {} }),
        ("sidebar-05", || rsx! { sidebar_05::Sidebar05 {} }),
        ("sidebar-06", || rsx! { sidebar_06::Sidebar06 {} }),
        ("sidebar-07", || rsx! { sidebar_07::Sidebar07 {} }),
        ("sidebar-08", || rsx! { sidebar_08::Sidebar08 {} }),
        ("sidebar-09", || rsx! { sidebar_09::Sidebar09 {} }),
        ("sidebar-10", || rsx! { sidebar_10::Sidebar10 {} }),
        ("sidebar-11", || rsx! { sidebar_11::Sidebar11 {} }),
        ("sidebar-12", || rsx! { sidebar_12::Sidebar12 {} }),
        ("sidebar-13", || rsx! { sidebar_13::Sidebar13 {} }),
        ("sidebar-14", || rsx! { sidebar_14::Sidebar14 {} }),
        ("sidebar-15", || rsx! { sidebar_15::Sidebar15 {} }),
        ("sidebar-16", || rsx! { sidebar_16::Sidebar16 {} }),
    ];
    for (name, app) in blocks {
        let html = render(app);
        assert!(
            html.contains(r#"data-slot="sidebar-wrapper""#),
            "{name}: no provider: {html}"
        );
        if name != "sidebar-13" {
            assert!(
                html.contains(r#"data-slot="sidebar""#),
                "{name}: no sidebar"
            );
            assert!(
                html.contains(r#"data-slot="sidebar-menu""#),
                "{name}: no menu"
            );
        }
    }
}

#[test]
fn an_open_icon_sidebar_is_expanded_with_no_collapsible() {
    let html = render(|| rsx! { sidebar_07::Sidebar07 {} });
    assert!(html.contains(r#"data-state="expanded""#), "{html}");
    assert!(html.contains(r#"data-collapsible="""#), "{html}");
}

#[test]
fn a_closed_icon_sidebar_collapses_to_icons() {
    let html = render(|| {
        rsx! { SidebarProvider { default_open: false, sidebar_07::AppSidebar {} } }
    });
    assert!(html.contains(r#"data-state="collapsed""#), "{html}");
    assert!(html.contains(r#"data-collapsible="icon""#), "{html}");
}

#[test]
fn the_docs_sidebar_marks_the_active_page() {
    let html = render(|| rsx! { sidebar_01::Sidebar01 {} });
    assert!(html.contains("Data Fetching"), "{html}");
    assert!(html.contains("data-active=true"), "{html}");
}

#[test]
fn the_file_tree_opens_components_and_ui() {
    let html = render(|| rsx! { sidebar_11::Sidebar11 {} });
    assert!(html.contains("button.tsx"), "{html}");
    assert!(html.contains("README.md"), "{html}");
}
