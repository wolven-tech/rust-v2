use dioxus::prelude::*;
use rv2_affect::date_picker::Day;
use rv2_kit::screens::regional_visibility_map::{
    InsightTab, Region, RegionChange, RegionalVisibilityMap,
};

use crate::kit::Item;

/// Harbor Labs' fourteen tracked countries, sampled over the last 30 days.
fn harbor_regions() -> Vec<Region> {
    let row = |region_id: &str,
               name: &str,
               flag: &str,
               figures: (f64, f64, f64),
               change: (f64, f64, f64)| Region {
        region_id: region_id.into(),
        name: name.into(),
        flag: Some(flag.into()),
        visibility: figures.0,
        share_of_voice: figures.1,
        sentiment: figures.2,
        change: RegionChange {
            visibility: change.0,
            share_of_voice: change.1,
            sentiment: change.2,
        },
    };
    vec![
        row(
            "840",
            "United States",
            "US",
            (65.0, 41.2, 0.42),
            (4.0, 1.8, 0.05),
        ),
        row(
            "124",
            "Canada",
            "CA",
            (52.4, 33.0, 0.37),
            (2.1, -0.6, -0.02),
        ),
        row(
            "826",
            "United Kingdom",
            "GB",
            (46.0, 28.3, 0.33),
            (1.5, 0.7, 0.02),
        ),
        row("076", "Brazil", "BR", (38.9, 22.7, 0.21), (3.2, 1.1, 0.04)),
        row("276", "Germany", "DE", (35.8, 21.1, 0.24), (0.9, 0.4, 0.01)),
        row(
            "484",
            "Mexico",
            "MX",
            (31.7, 18.5, 0.12),
            (-1.4, -0.9, 0.03),
        ),
        row(
            "250",
            "France",
            "FR",
            (29.5, 17.4, 0.18),
            (-2.0, -1.2, -0.03),
        ),
        row("380", "Italy", "IT", (22.3, 13.6, 0.11), (1.2, 0.5, 0.0)),
        row("724", "Spain", "ES", (19.6, 11.0, 0.09), (-0.8, -0.3, 0.02)),
        row("392", "Japan", "JP", (17.5, 10.2, 0.14), (0.3, -0.2, 0.06)),
        row(
            "032",
            "Argentina",
            "AR",
            (14.2, 8.9, 0.05),
            (0.6, 0.2, -0.01),
        ),
        row(
            "156",
            "China",
            "CN",
            (11.8, 6.4, -0.04),
            (-1.0, -0.6, -0.05),
        ),
        row(
            "682",
            "Saudi Arabia",
            "SA",
            (9.7, 5.5, 0.07),
            (-0.5, -0.4, -0.02),
        ),
        row("356", "India", "IN", (6.4, 3.1, 0.02), (0.4, 0.2, 0.01)),
    ]
}

#[component]
pub fn RegionalVisibilityMapDemo() -> Element {
    let mut last = use_signal(String::new);
    let period_end = Day {
        year: 2026,
        month: 11,
        day: 30,
    };
    rsx! {
        Item { slug: "regional-visibility-map", name: "RegionalVisibilityMap",
            RegionalVisibilityMap {
                region_rows: harbor_regions(),
                heading: "Regional Visibility",
                answer_count: 4800u32,
                reading_date: Some(period_end),
                default_tab: InsightTab::Regions,
                workspace_name: "Harbor Labs",
                on_tab_change: move |tab: InsightTab| last.set(format!("tab {}", tab.label())),
                on_navigate: move |label: String| last.set(format!("navigate {label}")),
                on_answers: move |_| last.set("answers".into()),
            }
            div { class: "gl-out", "data-out": "regional-visibility-map", "{last()}" }
        }
        Item { slug: "regional-visibility-map-loading", name: "RegionalVisibilityMap (loading)",
            RegionalVisibilityMap {
                workspace_name: "Harbor Labs",
                is_loading: true,
            }
        }
        Item { slug: "regional-visibility-map-empty", name: "RegionalVisibilityMap (empty)",
            RegionalVisibilityMap {
                workspace_name: "Harbor Labs",
                is_empty: true,
            }
        }
    }
}
