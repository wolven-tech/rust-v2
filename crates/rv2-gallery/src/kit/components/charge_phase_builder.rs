use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn ChargePhaseBuilderDemo() -> Element {
    use rv2_kit::components::charge_phase_builder::{
        CatalogItem, ChargePhaseBuilder, Line, LineKind, ProductLine, Recurrence, Schedule, Timing,
    };
    let mut last = use_signal(String::new);
    let kickoff = Line {
        line_id: "k1".into(),
        kind: LineKind::Product(ProductLine {
            name: "Kickoff workshop".into(),
            recurrence: Recurrence::Once,
            timing: Timing::UpFront,
            amount: "300".into(),
            quantity: "1".into(),
        }),
    };
    let catalog = vec![CatalogItem {
        option_name: "Platform seat".into(),
        recurrence: Recurrence::Monthly,
        unit_amount: 120.0,
    }];
    rsx! {
        Item { slug: "charge-phase-builder", name: "ChargePhaseBuilder",
            ChargePhaseBuilder {
                heading_text: "Contract phase",
                phase_label: "Rollout phase",
                item_options: catalog,
                starting_lines: vec![kickoff],
                starting_date: "2026-03-01",
                on_schedule_change: move |s: Schedule| last.set(format!("schedule {} lines {}", s.duration, s.lines.len())),
            }
            div { class: "gl-out", "data-out": "charge-phase-builder", "{last()}" }
        }
    }
}
