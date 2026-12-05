use dioxus::prelude::*;

use rv2_kit::components::hourly_latency_band::{HourPoint, HourlyLatencyBand};

use crate::kit::Item;

const TARGET_MS: f64 = 2000.0;
const WINDOW: u32 = 16;

/// Typical and slow-tail response times (ms) and runs for a support agent, by hour of day.
const DAY: [(f64, f64, u32); 24] = [
    (620.0, 1480.0, 96),
    (580.0, 1390.0, 88),
    (560.0, 1320.0, 71),
    (590.0, 1410.0, 64),
    (640.0, 1560.0, 58),
    (700.0, 1690.0, 66),
    (790.0, 1870.0, 112),
    (860.0, 1960.0, 188),
    (930.0, 1990.0, 260),
    (1010.0, 2410.0, 313),
    (1080.0, 2530.0, 340),
    (1120.0, 2180.0, 329),
    (1040.0, 1980.0, 281),
    (990.0, 1940.0, 297),
    (1050.0, 1900.0, 318),
    (960.0, 1940.0, 204),
    (900.0, 1830.0, 190),
    (840.0, 1720.0, 160),
    (790.0, 2050.0, 140),
    (760.0, 1790.0, 120),
    (730.0, 1680.0, 104),
    (690.0, 1600.0, 92),
    (650.0, 1510.0, 85),
    (630.0, 1450.0, 90),
];

fn point(hour: u32) -> HourPoint {
    let (p50_ms, p95_ms, runs) = DAY[(hour % 24) as usize];
    HourPoint {
        label: format!("{:02}", hour % 24),
        p50_ms,
        p95_ms,
        runs: Some(runs),
    }
}

/// The first sixteen hours of the day, so the newest label is "15".
fn opening_window() -> Vec<HourPoint> {
    (0..WINDOW).map(point).collect()
}

#[component]
pub fn HourlyLatencyBandDemo() -> Element {
    let mut hours = use_signal(opening_window);
    let mut last_action = use_signal(String::new);

    let advance = move |_: MouseEvent| {
        let mut list = hours.write();
        let newest = list
            .last()
            .and_then(|hour| hour.label.parse::<u32>().ok())
            .unwrap_or(0);
        if !list.is_empty() {
            list.remove(0);
        }
        list.push(point(newest + 1));
    };

    rsx! {
        Item { slug: "hourly-latency-band", name: "HourlyLatencyBand",
            HourlyLatencyBand {
                hours: hours(),
                target_ms: Some(TARGET_MS),
                heading: "Support agent latency",
                action_label: "Open",
                on_action: move |_| last_action.set("Opened the support queue".to_string()),
            }
            p { class: "kit-demo-note",
                if last_action().is_empty() {
                    "No action yet."
                } else {
                    "Last action: {last_action}"
                }
            }
            button { r#type: "button", onclick: advance, "Next hour" }
            button {
                r#type: "button",
                onclick: move |_: MouseEvent| hours.set(opening_window()),
                "Reset"
            }
        }
    }
}
