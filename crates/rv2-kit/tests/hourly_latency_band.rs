//! Hourly latency band checks: SSR of the main states, and the pure chart logic.

use dioxus::prelude::*;
use rv2_kit::components::hourly_latency_band::{
    HourMove, HourPoint, HourlyLatencyBand, band_bounds, caption, ceiling_ms, default_format_ms,
    describe_hour, headline, hour_title, label_marks, step_hour, valid_ms,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn hour(label: &str, p50: f64, p95: f64, runs: Option<u32>) -> HourPoint {
    HourPoint {
        label: label.into(),
        p50_ms: p50,
        p95_ms: p95,
        runs,
    }
}

/// Sixteen hours, every p95 under the 2000 ms target.
fn calm_hours() -> Vec<HourPoint> {
    (0..16)
        .map(|h| {
            hour(
                &format!("{h:02}"),
                600.0 + f64::from(h) * 10.0,
                1500.0 + f64::from(h) * 20.0,
                Some(100),
            )
        })
        .collect()
}

/// The calm day with one hour's p95 above the 2000 ms target.
fn breach_hours() -> Vec<HourPoint> {
    let mut hours = calm_hours();
    hours[9].p95_ms = 2400.0;
    hours
}

fn calm_app() -> Element {
    rsx! {
        HourlyLatencyBand { hours: calm_hours(), target_ms: Some(2000.0) }
    }
}

fn breach_app() -> Element {
    rsx! {
        HourlyLatencyBand { hours: breach_hours(), target_ms: Some(2000.0) }
    }
}

fn empty_app() -> Element {
    rsx! {
        HourlyLatencyBand { hours: Vec::new(), target_ms: Some(2000.0) }
    }
}

fn single_app() -> Element {
    rsx! {
        HourlyLatencyBand { hours: vec![hour("14", 600.0, 1500.0, Some(12))] }
    }
}

fn action_app() -> Element {
    rsx! {
        HourlyLatencyBand {
            hours: calm_hours(),
            on_action: move |_| {},
        }
    }
}

fn cut_app() -> Element {
    let mut hours = calm_hours();
    hours[4].p95_ms = 9000.0;
    rsx! {
        HourlyLatencyBand { hours }
    }
}

#[test]
fn calm_day_reads_stable_range_with_no_breach_styling() {
    let html = render(calm_app);
    assert!(html.contains("Stable range"), "{html}");
    assert!(!html.contains("Slow tail"), "{html}");
    assert!(!html.contains("kit-latency__seg--over"), "{html}");
    assert!(html.contains("Latency by hour, 16 hours"), "{html}");
}

#[test]
fn breaching_hour_draws_warning_segment_and_reads_slow_tail() {
    let html = render(breach_app);
    assert!(html.contains("Slow tail"), "{html}");
    assert!(html.contains("kit-latency__seg--over"), "{html}");
    assert!(html.contains("data-breach=\"true\""), "{html}");
}

#[test]
fn absent_on_action_renders_no_button() {
    let html = render(calm_app);
    assert!(!html.contains("kit-latency__action"), "{html}");
}

#[test]
fn present_on_action_renders_the_open_button() {
    let html = render(action_app);
    assert!(html.contains("kit-latency__action"), "{html}");
    assert!(html.contains(">Open<"), "{html}");
}

#[test]
fn empty_hours_keep_the_plot_with_no_bands_or_figures() {
    let html = render(empty_app);
    assert!(html.contains("kit-latency__plot"), "{html}");
    assert!(html.contains("0 hours"), "{html}");
    assert!(!html.contains("kit-latency__band"), "{html}");
    assert!(html.contains("kit-latency__figure\">–<"), "{html}");
}

#[test]
fn single_hour_range_is_its_own_p50_and_p95() {
    let html = render(single_app);
    assert!(html.contains("600ms – 1.5s"), "{html}");
    assert!(html.contains("14:00"), "{html}");
}

#[test]
fn outlier_past_the_ceiling_draws_a_break_mark() {
    let html = render(cut_app);
    assert!(html.contains("kit-latency__break"), "{html}");
}

#[test]
fn swapped_p95_is_drawn_from_the_lower_value() {
    assert_eq!(
        band_bounds(&hour("x", 900.0, 300.0, None)),
        Some((300.0, 900.0))
    );
    assert_eq!(
        band_bounds(&hour("x", 300.0, 900.0, None)),
        Some((300.0, 900.0))
    );
}

#[test]
fn missing_negative_and_infinite_values_are_not_drawn() {
    assert_eq!(band_bounds(&hour("x", f64::NAN, 900.0, None)), None);
    assert_eq!(band_bounds(&hour("x", 300.0, -1.0, None)), None);
    assert_eq!(band_bounds(&hour("x", 300.0, f64::INFINITY, None)), None);
    assert_eq!(valid_ms(f64::NAN), None);
}

#[test]
fn one_outlier_does_not_set_the_scale() {
    let mut hours = calm_hours();
    hours[0].p95_ms = 90_000.0;
    let ceiling = ceiling_ms(&hours, None);
    assert!(ceiling < 3_000.0, "ceiling {ceiling}");
}

#[test]
fn description_names_label_runs_p95_and_p50_in_words() {
    let sample = hour("18", 737.0, 2000.0, Some(313));
    assert_eq!(
        describe_hour(&sample, None),
        "18:00, 313 runs, p95 2.0 seconds, p50 737 milliseconds"
    );
}

#[test]
fn description_states_a_breach_in_words() {
    let sample = hour("18", 737.0, 2000.0, Some(313));
    assert_eq!(
        describe_hour(&sample, Some(1500.0)),
        "18:00, 313 runs, p95 2.0 seconds, p50 737 milliseconds, above the 1.5 second target"
    );
}

#[test]
fn default_format_is_milliseconds_below_a_second_and_seconds_above() {
    assert_eq!(default_format_ms(840.0), "840ms");
    assert_eq!(default_format_ms(2400.0), "2.4s");
    assert_eq!(default_format_ms(999.6), "1.0s");
}

#[test]
fn plain_hour_numbers_read_on_the_hour() {
    assert_eq!(hour_title("9"), "09:00");
    assert_eq!(hour_title("14:30"), "14:30");
    assert_eq!(hour_title("Mon"), "Mon");
}

#[test]
fn headline_and_caption_follow_the_bands() {
    let hours = calm_hours();
    assert_eq!(headline(&hours), Some((600.0, 1800.0)));
    assert_eq!(caption(&hours, Some(2000.0)), "Stable range");
    assert_eq!(caption(&breach_hours(), Some(2000.0)), "Slow tail");
    assert_eq!(caption(&[], Some(2000.0)), "");
}

#[test]
fn keyboard_steps_walk_in_time_order_and_clamp() {
    assert_eq!(step_hour(None, 16, HourMove::Earlier), Some(15));
    assert_eq!(step_hour(None, 16, HourMove::Later), Some(15));
    assert_eq!(step_hour(Some(5), 16, HourMove::Earlier), Some(4));
    assert_eq!(step_hour(Some(15), 16, HourMove::Later), Some(15));
    assert_eq!(step_hour(Some(0), 16, HourMove::Earlier), Some(0));
    assert_eq!(step_hour(Some(7), 16, HourMove::Oldest), Some(0));
    assert_eq!(step_hour(Some(7), 16, HourMove::Newest), Some(15));
    assert_eq!(step_hour(None, 0, HourMove::Newest), None);
}

#[test]
fn label_thinning_always_keeps_the_newest_hour() {
    let labels: Vec<String> = (0..16).map(|h| format!("{h:02}")).collect();
    let marks = label_marks(&labels);
    assert!(marks.len() <= 12, "{marks:?}");
    assert_eq!(marks.last(), Some(&15));

    let long: Vec<String> = (0..16).map(|h| format!("{h:02}:00")).collect();
    let marks = label_marks(&long);
    assert!(marks.len() <= 6, "{marks:?}");
    assert_eq!(marks.last(), Some(&15));

    let short: Vec<String> = (0..5).map(|h| format!("{h:02}")).collect();
    assert_eq!(label_marks(&short), vec![0, 1, 2, 3, 4]);
}
