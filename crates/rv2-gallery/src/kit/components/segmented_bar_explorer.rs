use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn SegmentedBarExplorerDemo() -> Element {
    use rv2_kit::components::segmented_bar_explorer::{
        GroupingAxis, MetricDef, SegmentedBarExplorer, TallyRow,
    };
    use std::collections::BTreeMap;
    const REGIONS: [&str; 4] = ["North", "South", "East", "West"];
    const STATUSES: [&str; 3] = ["Open", "In review", "Closed"];
    const PRIORITIES: [&str; 3] = ["High", "Medium", "Low"];
    let rows = || -> Vec<TallyRow> {
        (0..118usize)
            .map(|i| TallyRow {
                axis: BTreeMap::from([
                    (
                        "region".to_string(),
                        REGIONS[(i * 3 + i / 7) % 4].to_string(),
                    ),
                    ("status".to_string(), STATUSES[(i + i / 5) % 3].to_string()),
                    (
                        "priority".to_string(),
                        PRIORITIES[(i * 2 + i / 9) % 3].to_string(),
                    ),
                ]),
                metrics: BTreeMap::from([("hours".to_string(), (1 + (i * 37) % 23) as f64)]),
            })
            .collect()
    };
    let axes = || {
        vec![
            GroupingAxis {
                axis_key: "region".into(),
                axis_label: "Region".into(),
                axis_values: REGIONS.map(String::from).to_vec(),
            },
            GroupingAxis {
                axis_key: "status".into(),
                axis_label: "Status".into(),
                axis_values: STATUSES.map(String::from).to_vec(),
            },
            GroupingAxis {
                axis_key: "priority".into(),
                axis_label: "Priority".into(),
                axis_values: PRIORITIES.map(String::from).to_vec(),
            },
        ]
    };
    let metrics = || {
        vec![
            MetricDef {
                metric_key: "tickets".into(),
                metric_label: "Tickets".into(),
                unit: "tickets".into(),
                source_field: None,
            },
            MetricDef {
                metric_key: "hours".into(),
                metric_label: "Hours".into(),
                unit: "h".into(),
                source_field: Some("hours".into()),
            },
        ]
    };
    rsx! {
        Item { slug: "segmented-bar-explorer", name: "SegmentedBarExplorer",
            SegmentedBarExplorer {
                tally_rows: rows(),
                grouping_axes: axes(),
                metric_defs: metrics(),
                heading_text: "Tickets by region",
                start_metric: "tickets",
                start_axis: "region",
                start_stack: "status",
            }
        }
        Item { slug: "segmented-bar-explorer-focus", name: "SegmentedBarExplorer (East focused, Low hidden)",
            SegmentedBarExplorer {
                tally_rows: rows(),
                grouping_axes: axes(),
                metric_defs: metrics(),
                heading_text: "Hours by region",
                start_metric: "hours",
                start_axis: "region",
                start_stack: "priority",
                start_focus: "East",
                start_hidden: vec!["Low".to_string()],
            }
        }
    }
}
