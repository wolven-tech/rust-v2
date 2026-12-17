use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn SheetGridDemo() -> Element {
    use rv2_kit::components::sheet_grid::{Column, ColumnKind, GridRow, SheetGrid, TagTone, Tone};
    use std::collections::BTreeMap;
    let mut last = use_signal(String::new);
    let mut rows = use_signal(|| {
        [
            (
                "ledger",
                "Ledger Pro",
                "Core",
                "ledgerpro.example",
                "2027-03-01",
            ),
            (
                "mailroom",
                "Mailroom",
                "Planned",
                "mailroom.example",
                "2027-01-15",
            ),
            (
                "pixel",
                "Pixel Tools",
                "Trial",
                "pixeltools.example",
                "2026-12-09",
            ),
            (
                "atlas",
                "Atlas Notes",
                "Core",
                "atlas.example",
                "2027-06-30",
            ),
            (
                "forms",
                "Old Forms",
                "Retired",
                "oldforms.example",
                "2026-11-30",
            ),
        ]
        .into_iter()
        .map(|(id, title, tag, site, renews)| GridRow {
            row_id: id.into(),
            row_logo: None,
            values: BTreeMap::from([
                ("title".to_string(), title.to_string()),
                ("tag".to_string(), tag.to_string()),
                ("link".to_string(), site.to_string()),
                ("renews".to_string(), renews.to_string()),
            ]),
        })
        .collect::<Vec<GridRow>>()
    });
    let columns = vec![
        Column {
            column_width: Some(180),
            ..Column::new("title", "Tool", ColumnKind::Title)
        },
        Column {
            column_width: Some(120),
            tag_choices: ["Core", "Planned", "Trial", "Retired"]
                .map(String::from)
                .to_vec(),
            ..Column::new("tag", "Status", ColumnKind::Tag)
        },
        Column::new("link", "Site", ColumnKind::Link),
        Column::new("renews", "Renews", ColumnKind::Text),
    ];
    rsx! {
        Item { slug: "sheet-grid", name: "SheetGrid",
            SheetGrid {
                grid_heading: "Tool renewals",
                grid_columns: columns,
                grid_rows: rows(),
                tag_tones: vec![
                    TagTone { tag: "Core".into(), tone: Tone::Positive },
                    TagTone { tag: "Planned".into(), tone: Tone::Info },
                    TagTone { tag: "Trial".into(), tone: Tone::Highlight },
                    TagTone { tag: "Retired".into(), tone: Tone::Muted },
                ],
                on_rows_change: move |next: Vec<GridRow>| {
                    last.set(format!("rows {}", next.len()));
                    rows.set(next);
                },
                on_checked_change: move |ids: Vec<String>| last.set(format!("checked {}", ids.len())),
            }
            div { class: "gl-out", "data-out": "sheet-grid", "{last()}" }
        }
    }
}
