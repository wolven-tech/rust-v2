use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn ParallelWorkGridDemo() -> Element {
    use rv2_kit::components::parallel_work_grid::{Item as GridItem, ItemState, ParallelWorkGrid};
    let mut last = use_signal(String::new);
    let item = |id: &str, state: ItemState, start: f64, end: Option<f64>| GridItem {
        item_id: id.into(),
        item_label: format!("Chunk {id}"),
        item_state: state,
        worker_name: Some("Worker".into()),
        start_offset: Some(start),
        end_offset: end,
        item_cost: Some(0.03),
        attempt_count: 1,
        output_value: None,
        error_text: if state == ItemState::Failed {
            Some("timeout".into())
        } else {
            None
        },
    };
    let items: Vec<GridItem> = (1..=240)
        .map(|n: u32| {
            let id = n.to_string();
            let start = f64::from(n % 7);
            match n % 10 {
                0 => item(&id, ItemState::Failed, start, Some(start + 2.0)),
                1..=5 => item(
                    &id,
                    ItemState::Done,
                    start,
                    Some(start + 3.0 + f64::from(n % 4)),
                ),
                6 => item(&id, ItemState::InProgress, start, None),
                7 => item(&id, ItemState::Retrying, start, None),
                _ => item(&id, ItemState::Queued, start, None),
            }
        })
        .collect();
    rsx! {
        Item { slug: "parallel-work-grid", name: "ParallelWorkGrid",
            ParallelWorkGrid {
                job_items: items,
                job_name: "Translate 240 chunks",
                concurrency: Some(3),
                clock_offset: 6.0,
                on_retry: move |ids: Vec<String>| last.set(format!("retry {}", ids.join(","))),
                on_pick: move |i: Option<GridItem>| last.set(format!("pick {}", i.map(|x| x.item_id).unwrap_or("none".into()))),
            }
            div { class: "gl-out", "data-out": "parallel-work-grid", "{last()}" }
        }
    }
}
