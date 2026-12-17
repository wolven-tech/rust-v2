use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn MetricTileDemo() -> Element {
    use rv2_kit::components::metric_tile::{MetricTile, MetricTileGroup, MetricValue};
    let mut last = use_signal(String::new);
    let mut period = use_signal(|| 0usize);
    let line = || {
        rsx! {
            svg { view_box: "0 0 240 56", preserve_aspect_ratio: "none", fill: "none", stroke: "currentColor", "stroke-width": "1.6", "aria-hidden": "true",
                path { d: "M0 44 L40 36 L80 40 L120 24 L160 28 L200 14 L240 16" }
            }
        }
    };
    let columns = || {
        rsx! {
            svg { view_box: "0 0 240 56", preserve_aspect_ratio: "none", fill: "currentColor", "aria-hidden": "true",
                rect { x: "4", y: "30", width: "22", height: "26" }
                rect { x: "38", y: "22", width: "22", height: "34" }
                rect { x: "72", y: "34", width: "22", height: "22" }
                rect { x: "106", y: "18", width: "22", height: "38" }
                rect { x: "140", y: "26", width: "22", height: "30" }
                rect { x: "174", y: "12", width: "22", height: "44" }
                rect { x: "208", y: "20", width: "22", height: "36" }
            }
        }
    };
    rsx! {
        Item { slug: "metric-tile", name: "MetricTile",
            MetricTileGroup {
                group_label: "Summary",
                header_control: Some(rsx! {
                    div { class: "kit-tile__segments", role: "group", "aria-label": "Period",
                        button { r#type: "button", class: "kit-tile__segment", "aria-pressed": if period() == 0 { "true" } else { "false" }, onclick: move |_| { period.set(0); last.set("7 days".into()); }, "7 days" }
                        button { r#type: "button", class: "kit-tile__segment", "aria-pressed": if period() == 1 { "true" } else { "false" }, onclick: move |_| { period.set(1); last.set("30 days".into()); }, "30 days" }
                    }
                }),
                MetricTile {
                    metric_label: "Open tasks",
                    metric_mark: Some(rsx! {
                        svg { width: "14", height: "14", view_box: "0 0 16 16", fill: "none", stroke: "currentColor", "stroke-width": "1.6", "stroke-linecap": "round",
                            path { d: "M2.5 4.5l1.5 1.5 2.5-2.5M2.5 11.5l1.5 1.5 2.5-2.5M9 4.5h4.5M9 11.5h4.5" }
                        }
                    }),
                    metric_value: MetricValue::Number(42.0),
                    change_percent: Some(12.5),
                    change_note: Some("against the prior seven days".to_string()),
                    inline_chart: Some(line()),
                    footer_content: Some(rsx! { "Read 23 Nov 2026" }),
                    on_activate: move |_| last.set("open tasks".into()),
                }
                MetricTile {
                    metric_label: "Median latency",
                    metric_mark: Some(rsx! {
                        svg { width: "14", height: "14", view_box: "0 0 16 16", fill: "none", stroke: "currentColor", "stroke-width": "1.6",
                            circle { cx: "8", cy: "8", r: "5.5" }
                            path { d: "M8 5v3.2l2 1.3" }
                        }
                    }),
                    metric_value: MetricValue::Text("1.2 s".to_string()),
                    change_percent: Some(-4.0),
                    change_note: Some("against the prior seven days".to_string()),
                    lower_is_better: true,
                    inline_chart: Some(line()),
                    footer_content: Some(rsx! { "Read 23 Nov 2026" }),
                }
                MetricTile {
                    metric_label: "Cost",
                    metric_value: MetricValue::Text("$18.40".to_string()),
                    change_percent: Some(7.8),
                    change_note: Some("against the prior seven days".to_string()),
                    lower_is_better: true,
                    inline_chart: Some(columns()),
                    footer_content: Some(rsx! { "Read 23 Nov 2026" }),
                }
                MetricTile {
                    metric_label: "Failed runs",
                    metric_value: MetricValue::Number(3.0),
                    change_percent: Some(-25.0),
                    change_note: Some("against the prior seven days".to_string()),
                    lower_is_better: true,
                    inline_chart: Some(line()),
                    footer_content: Some(rsx! { "Read 23 Nov 2026" }),
                }
            }
            MetricTileGroup { group_label: "Loading example",
                MetricTile {
                    metric_label: "Cost",
                    metric_value: MetricValue::Number(0.0),
                    is_loading: true,
                    inline_chart: Some(line()),
                }
            }
            div { class: "gl-out", "data-out": "metric-tile", "{last()}" }
        }
    }
}
