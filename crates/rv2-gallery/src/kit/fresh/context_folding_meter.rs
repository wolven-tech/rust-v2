use dioxus::prelude::*;
use rv2_kit::components::context_folding_meter::{
    ContextFoldingMeter, ContextItem, ItemKind, Source,
};

use crate::kit::Item;

/// The entries the second group compacts: the plan, both file reads and the note.
const COMPACTED: [&str; 4] = ["plan", "file-a", "file-b", "note"];

fn named(name: &str) -> Source {
    Source {
        name: name.into(),
        mark: None,
        glyph: None,
    }
}

fn demo_items() -> Vec<ContextItem> {
    let mut tools = ContextItem::new("tools", ItemKind::Tools, "Tool definitions", 9_800.0);
    tools.sources = vec![
        named("Repo search"),
        named("Issue tracker"),
        named("Docs index"),
        named("Calendar"),
    ];
    tools.sources_total = Some(6);
    vec![
        ContextItem::new("system", ItemKind::System, "System prompt", 3_200.0),
        tools,
        ContextItem::new(
            "user-1",
            ItemKind::User,
            "Request: fix the rounding bug",
            400.0,
        ),
        ContextItem::new("plan", ItemKind::Assistant, "Plan", 600.0),
        ContextItem::new("search", ItemKind::Tool, "Code search: round_to", 6_200.0),
        ContextItem::new("file-a", ItemKind::File, "Read src/money.rs", 18_400.0),
        ContextItem::new("file-b", ItemKind::File, "Read src/format.rs", 14_100.0),
        ContextItem::new(
            "note",
            ItemKind::Assistant,
            "Note on half-even rounding",
            1_200.0,
        ),
    ]
}

/// Keeps the entries in place and appends the summary that folds them.
fn fold_entries(list: &mut Vec<ContextItem>) {
    let mut summary = ContextItem::new(
        "summary-1",
        ItemKind::Summary,
        "Earlier reads and notes",
        2_400.0,
    );
    summary.folds = COMPACTED.iter().map(|id| id.to_string()).collect();
    summary.tokens_before = Some(34_300.0);
    list.push(summary);
}

#[component]
pub fn ContextFoldingMeterDemo() -> Element {
    let mut last = use_signal(String::new);
    let mut entries = use_signal(demo_items);
    let mut compacting = use_signal(Vec::<String>::new);
    rsx! {
        Item { slug: "context-folding-meter", name: "ContextFoldingMeter",
            ContextFoldingMeter {
                items: demo_items(),
                window_size: 200_000.0,
                model_tag: "Model A",
                title: "Fix the rounding bug",
                on_compact: move |_| last.set("Compact requested".to_string()),
            }
            div { class: "gl-out", "data-out": "context-folding-meter", "{last()}" }
        }
        Item { slug: "context-folding-meter-after", name: "After compacting",
            ContextFoldingMeter {
                items: entries(),
                window_size: 200_000.0,
                model_tag: "Model A",
                title: "Fix the rounding bug",
                compacting_ids: compacting(),
                on_compact: move |_| {
                    if !compacting().is_empty()
                        || entries().iter().any(|item| item.kind == ItemKind::Summary)
                    {
                        return;
                    }
                    compacting.set(COMPACTED.iter().map(|id| id.to_string()).collect());
                    spawn(async move {
                        let _ = document::eval("await new Promise((resolve) => setTimeout(resolve, 1200));").await;
                        entries.with_mut(fold_entries);
                        compacting.set(Vec::new());
                    });
                },
            }
        }
    }
}
