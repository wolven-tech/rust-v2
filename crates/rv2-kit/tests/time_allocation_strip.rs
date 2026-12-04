//! Render and logic checks for the time allocation strip: the tile at rest, the empty and
//! live states, the merged `Other` part, the action button's place in tab order, and the
//! stylesheet's responsive and motion rules.

use dioxus::prelude::*;
use rv2_kit::agents::time_allocation_strip::{
    DEFAULT_TICK_COUNT, Part, Share, TimeAllocationStrip, TimeSlice, clamp_ticks,
    default_format_duration, displayed_parts, live_tick, names_too_long, shares, spoken_duration,
    tick_owners, total_ms,
};
use rv2_kit::components::series_trend_chart::SeriesTone;

const MINUTE: u64 = 60_000;
const HOUR: u64 = 60 * MINUTE;

fn hours(label: &str, id: &str, h: f64) -> TimeSlice {
    TimeSlice {
        id: id.to_string(),
        label: label.to_string(),
        ms: Some(h * HOUR as f64),
        color: None,
    }
}

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

/// The opening tag of the element whose class attribute is exactly `class`.
fn tag_of<'a>(html: &'a str, class: &str) -> &'a str {
    let at = html
        .find(&format!("class=\"{class}\""))
        .unwrap_or_else(|| panic!("no element with class {class}"));
    let start = html[..at].rfind('<').expect("opening bracket");
    let end = at + html[at..].find('>').expect("closing bracket");
    &html[start..=end]
}

fn owner_counts(ms: &[f64], tick_count: u32) -> Vec<usize> {
    let owners = tick_owners(ms, tick_count);
    (0..ms.len())
        .map(|part| owners.iter().filter(|o| **o == Some(part)).count())
        .collect()
}

fn demo_at_rest() -> Vec<TimeSlice> {
    vec![
        TimeSlice {
            id: "working".into(),
            label: "Working".into(),
            ms: Some((25 * 60 + 10) as f64 * MINUTE as f64),
            color: None,
        },
        TimeSlice {
            id: "tools".into(),
            label: "Tool calls".into(),
            ms: Some((6 * 60 + 30) as f64 * MINUTE as f64),
            color: None,
        },
        TimeSlice {
            id: "waiting".into(),
            label: "Waiting on you".into(),
            ms: Some((10 * 60 + 40) as f64 * MINUTE as f64),
            color: None,
        },
        TimeSlice {
            id: "idle".into(),
            label: "Idle".into(),
            ms: Some((3 * 60 + 40) as f64 * MINUTE as f64),
            color: Some(SeriesTone::Muted),
        },
    ]
}

fn at_rest() -> Element {
    rsx! {
        TimeAllocationStrip {
            title: "Support agent, this week",
            slices: demo_at_rest(),
            is_live: true,
            action_label: "Open",
            on_action: move |_| {},
        }
    }
}

fn at_rest_without_action() -> Element {
    rsx! {
        TimeAllocationStrip { slices: demo_at_rest() }
    }
}

fn empty() -> Element {
    rsx! {
        TimeAllocationStrip { slices: Vec::new() }
    }
}

fn five_parts() -> Element {
    let slices = vec![
        hours("Alpha", "a", 10.0),
        hours("Beta", "b", 8.0),
        hours("Gamma", "c", 6.0),
        hours("Delta", "d", 2.0),
        hours("Epsilon", "e", 1.0),
    ];
    rsx! {
        TimeAllocationStrip { slices }
    }
}

fn live_and_quiet() -> Element {
    rsx! {
        TimeAllocationStrip { slices: demo_at_rest(), is_live: false }
    }
}

fn long_names() -> Element {
    let slices = vec![
        hours("A long part name that the legend cannot hold", "x", 4.0),
        hours("Short", "y", 2.0),
    ];
    rsx! {
        TimeAllocationStrip { slices }
    }
}

#[test]
fn ten_five_five_hours_split_sixty_ticks_as_thirty_fifteen_fifteen() {
    let parts = displayed_parts(&[
        hours("A", "a", 10.0),
        hours("B", "b", 5.0),
        hours("C", "c", 5.0),
    ]);
    let ms: Vec<f64> = parts.iter().map(|p| p.ms).collect();
    assert_eq!(owner_counts(&ms, 60), vec![30, 15, 15]);
    assert_eq!(tick_owners(&ms, 60).len(), 60);
    assert_eq!(
        default_format_duration(total_ms(&[
            hours("A", "a", 10.0),
            hours("B", "b", 5.0),
            hours("C", "c", 5.0),
        ]) as u64),
        "20h 0m"
    );
}

#[test]
fn default_tick_count_is_sixty_and_clamps_to_twelve_through_one_sixty() {
    assert_eq!(DEFAULT_TICK_COUNT, 60);
    assert_eq!(clamp_ticks(0), 12);
    assert_eq!(clamp_ticks(11), 12);
    assert_eq!(clamp_ticks(60), 60);
    assert_eq!(clamp_ticks(500), 160);
}

#[test]
fn every_timed_part_gets_at_least_one_tick() {
    let ms = [1.0, 1_000_000.0];
    let counts = owner_counts(&ms, 12);
    assert!(counts.iter().all(|c| *c >= 1));
    assert_eq!(counts.iter().sum::<usize>(), 12);
}

#[test]
fn durations_above_one_hundred_hours_read_in_days_and_hours() {
    assert_eq!(default_format_duration(108 * HOUR), "4d 12h");
    assert_eq!(default_format_duration(100 * HOUR), "100h 0m");
    assert_eq!(default_format_duration(38 * HOUR + 48 * MINUTE), "38h 48m");
    assert_eq!(default_format_duration(0), "0h 0m");
}

#[test]
fn spoken_duration_reads_in_words_for_screen_readers() {
    assert_eq!(
        spoken_duration(10 * HOUR + 41 * MINUTE),
        "10 hours 41 minutes"
    );
    assert_eq!(spoken_duration(3 * HOUR), "3 hours");
    assert_eq!(spoken_duration(MINUTE), "1 minute");
    assert_eq!(spoken_duration(0), "0 minutes");
}

#[test]
fn shares_of_one_hundred_sum_to_one_hundred_with_largest_remainder() {
    assert_eq!(
        shares(&[10.0, 5.0, 5.0]),
        vec![Share::Percent(50), Share::Percent(25), Share::Percent(25)]
    );
    assert_eq!(
        shares(&[1.0, 1.0, 1.0]),
        vec![Share::Percent(34), Share::Percent(33), Share::Percent(33)]
    );
    let at_rest_ms = [
        25.0 * 60.0 + 10.0,
        6.0 * 60.0 + 30.0,
        10.0 * 60.0 + 40.0,
        3.0 * 60.0 + 40.0,
    ];
    let sum: u32 = shares(&at_rest_ms)
        .iter()
        .map(|share| match share {
            Share::Percent(p) => *p,
            Share::UnderOne => 0,
        })
        .sum();
    assert_eq!(sum, 100);
}

#[test]
fn a_share_under_one_percent_reads_less_than_one_and_is_left_out_of_the_sum() {
    let ms = [0.1 * HOUR as f64, 5.0 * HOUR as f64, 5.0 * HOUR as f64];
    let s = shares(&ms);
    assert_eq!(s[0], Share::UnderOne);
    assert_eq!(s[0].text(), "<1%");
    assert_eq!(s[1], Share::Percent(50));
    assert_eq!(s[2], Share::Percent(50));
}

#[test]
fn five_slices_keep_the_three_largest_in_slice_order_and_merge_two_into_other() {
    let parts = displayed_parts(&[
        hours("Beta", "b", 8.0),
        hours("Alpha", "a", 10.0),
        hours("Delta", "d", 2.0),
        hours("Gamma", "c", 6.0),
        hours("Epsilon", "e", 1.0),
    ]);
    let labels: Vec<&str> = parts.iter().map(|p| p.label.as_str()).collect();
    assert_eq!(labels, vec!["Beta", "Alpha", "Gamma", "Other (2)"]);
    let other = parts.last().expect("other part");
    assert!(other.merged);
    assert_eq!(other.tone, SeriesTone::Muted);
    assert!((other.ms - 3.0 * HOUR as f64).abs() < 1e-6);
}

#[test]
fn missing_negative_and_non_finite_times_count_as_zero() {
    let slices = vec![
        TimeSlice {
            id: "none".into(),
            label: "None".into(),
            ms: None,
            color: None,
        },
        TimeSlice {
            id: "neg".into(),
            label: "Negative".into(),
            ms: Some(-5.0 * HOUR as f64),
            color: None,
        },
        TimeSlice {
            id: "nan".into(),
            label: "Nan".into(),
            ms: Some(f64::NAN),
            color: None,
        },
        TimeSlice {
            id: "inf".into(),
            label: "Inf".into(),
            ms: Some(f64::INFINITY),
            color: None,
        },
        hours("Real", "real", 2.0),
    ];
    let parts = displayed_parts(&slices);
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].label, "Real");
    assert!((total_ms(&slices) - 2.0 * HOUR as f64).abs() < 1e-6);
    assert_eq!(shares(&[parts[0].ms]), vec![Share::Percent(100)]);
}

#[test]
fn the_live_tick_is_the_last_tick_of_the_first_part() {
    let ms = [10.0 * HOUR as f64, 5.0 * HOUR as f64, 5.0 * HOUR as f64];
    assert_eq!(live_tick(&tick_owners(&ms, 60)), Some(29));
    assert_eq!(live_tick(&tick_owners(&ms[..1], 60)), Some(59));
    assert_eq!(live_tick(&tick_owners(&[], 60)), None);
}

#[test]
fn an_empty_strip_has_no_owners_and_no_parts() {
    assert!(displayed_parts(&[]).is_empty());
    let owners = tick_owners(&[], 60);
    assert_eq!(owners.len(), 60);
    assert!(owners.iter().all(Option::is_none));
}

#[test]
fn names_too_long_for_the_legend_are_detected_by_length() {
    let part = |label: &str| Part {
        label: label.to_string(),
        ms: 1.0,
        tone: SeriesTone::Series1,
        merged: false,
    };
    assert!(names_too_long(&[part(&"x".repeat(30))]));
    assert!(!names_too_long(&[
        part("Working"),
        part("Tool calls"),
        part("Idle")
    ]));
}

#[test]
fn at_rest_tile_lists_header_summary_strip_and_four_cells_in_that_order() {
    let html = render(at_rest);
    let head = html.find("kit-tas__head").expect("header");
    let summary = html.find("kit-tas__summary").expect("summary");
    let strip = html.find("class=\"kit-tas__strip\"").expect("strip");
    let cells = html.find("class=\"kit-tas__cells\"").expect("cells");
    let action = html.find("kit-tas__action").expect("action");
    assert!(head < summary && summary < strip && strip < cells);
    assert!(
        cells < action,
        "the action button comes after the part cells in tab order"
    );
    assert_eq!(html.matches("class=\"kit-tas__cell\"").count(), 4);
    assert_eq!(html.matches("class=\"kit-tas__tick\"").count(), 60);
}

#[test]
fn at_rest_tile_shows_total_shares_and_accessible_cell_names() {
    let html = render(at_rest);
    assert!(html.contains("Support agent, this week"));
    assert!(html.contains("46h 0m"));
    assert!(html.contains("aria-label=\"Waiting on you, 10 hours 40 minutes, 23 percent\""));
    assert!(html.contains("aria-label=\"Working, 25 hours 10 minutes, 55 percent\""));
    assert!(html.contains("55%"));
    assert!(html.contains("8%"));
}

#[test]
fn live_tile_marks_the_root_and_exactly_one_tick() {
    let html = render(at_rest);
    assert_eq!(html.matches("data-live=\"true\"").count(), 2);
    let quiet = render(live_and_quiet);
    assert_eq!(quiet.matches("data-live=\"true\"").count(), 0);
}

#[test]
fn wave_flag_is_on_the_strip_at_first_view() {
    let html = render(at_rest);
    assert!(tag_of(&html, "kit-tas__strip").contains("data-wave=\"true\""));
}

#[test]
fn strip_is_hidden_from_assistive_technology() {
    let html = render(at_rest);
    assert!(tag_of(&html, "kit-tas__strip").contains("aria-hidden=\"true\""));
}

#[test]
fn action_button_renders_only_with_on_action_and_is_a_button() {
    let with_action = render(at_rest);
    let tag = tag_of(&with_action, "kit-tas__action");
    assert!(tag.starts_with("<button"));
    assert!(tag.contains("type=\"button\""));
    assert!(with_action.contains("Open"));
    let without = render(at_rest_without_action);
    assert!(!without.contains("kit-tas__action"));
}

#[test]
fn empty_state_reads_zero_with_no_cells_and_no_filled_ticks() {
    let html = render(empty);
    assert!(html.contains("0h 0m"));
    assert_eq!(html.matches("class=\"kit-tas__cell\"").count(), 0);
    assert_eq!(html.matches("data-tone=\"empty\"").count(), 60);
    assert!(!html.contains("kit-tas__cells\""));
}

#[test]
fn five_parts_render_other_with_its_merged_share_and_name() {
    let html = render(five_parts);
    assert!(html.contains("Other (2)"));
    assert!(html.contains("aria-label=\"Other (2), 3 hours, 11 percent\""));
    assert_eq!(html.matches("class=\"kit-tas__cell\"").count(), 4);
}

#[test]
fn long_names_flag_the_tile_so_the_legend_hides_and_cells_show_names() {
    let html = render(long_names);
    assert!(tag_of(&html, "kit-tas").contains("data-names-long=\"true\""));
    let short = render(at_rest);
    assert!(tag_of(&short, "kit-tas").contains("data-names-long=\"false\""));
}

#[test]
fn stylesheet_hides_the_legend_and_shows_cell_names_below_the_narrow_container() {
    let css = include_str!("../assets/time-allocation-strip.css");
    assert!(css.contains("container: kit-tas / inline-size"));
    assert!(css.contains("@container kit-tas (max-width: 24rem)"));
    assert!(css.contains(".kit-tas__cell-name"));
}

#[test]
fn stylesheet_turns_off_the_wave_and_the_shimmer_under_reduced_motion() {
    let css = include_str!("../assets/time-allocation-strip.css");
    let block = css
        .split("@media (prefers-reduced-motion: reduce)")
        .nth(1)
        .expect("reduced motion block");
    assert!(block.contains("animation: none !important"));
    assert!(css.contains("kit-tas-shimmer"));
    assert!(css.contains("[data-live=\"true\"]"));
}

#[test]
fn stylesheet_takes_every_colour_from_kit_tokens() {
    let css = include_str!("../assets/time-allocation-strip.css");
    assert!(!css.contains('#'), "hex colours bypass the kit tokens");
    assert!(!css.contains("rgb("), "rgb colours bypass the kit tokens");
}
