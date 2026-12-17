use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::blocks::expandable_panel_strip::{
    ExpandablePanelStrip, StripPanel, edge_index, wrap_index,
};

#[test]
fn expandable_strip_shows_seven_tiles_with_the_open_one_as_a_tabpanel() {
    fn app() -> Element {
        let names = ["One", "Two", "Three", "Four", "Five", "Six", "Seven"];
        let panels = names
            .iter()
            .map(|n| StripPanel {
                id: n.to_string(),
                title: n.to_string(),
                caption: format!("{n} caption"),
                preview: rsx! { span { "preview" } },
            })
            .collect();
        rsx! {
            ExpandablePanelStrip {
                panels: panels,
                heading: "Specialist agents, one at a time".to_string(),
                intro: "Each agent has its own steps, tools and limits.".to_string(),
                initial_open_id: "Four".to_string(),
            }
        }
    }
    let html = render(app);
    assert_eq!(
        html.matches("role=\"tab\"").count(),
        6,
        "six collapsed tiles"
    );
    assert_eq!(html.matches("role=\"tabpanel\"").count(), 1);
    assert!(html.contains("Specialist agents, one at a time"));
    assert!(
        html.contains("data-peek"),
        "neighbours of the open card are marked"
    );
    assert!(
        html.contains("<strong>Four</strong>"),
        "the caption row names the open agent in bold"
    );
}

#[test]
fn expandable_strip_next_on_the_last_tile_wraps_to_the_first() {
    assert_eq!(wrap_index(7, 6, 1), 0);
    assert_eq!(wrap_index(7, 0, -1), 6);
}

#[test]
fn strip_wraps_and_edges() {
    assert_eq!(wrap_index(3, 2, 1), 0);
    assert_eq!(wrap_index(3, 0, -1), 2);
    assert_eq!(edge_index(5, true), 4);
    assert_eq!(edge_index(5, false), 0);
}

#[test]
fn ssr_expandable_strip_one_tab_selected() {
    use rv2_kit::blocks::expandable_panel_strip::{ExpandablePanelStrip, StripPanel};
    fn app() -> Element {
        rsx! {
            ExpandablePanelStrip {
                panels: vec![
                    StripPanel { id: "a".into(), title: "Alpha".into(), caption: "c".into(), preview: rsx! { span { "A" } } },
                    StripPanel { id: "b".into(), title: "Beta".into(), caption: "c".into(), preview: rsx! { span { "B" } } },
                ],
            }
        }
    }
    let html = render(app);
    assert_eq!(
        html.matches("role=\"tab\"").count(),
        1,
        "the collapsed tile is the only tab"
    );
    assert!(html.contains("role=\"tabpanel\""));
}
