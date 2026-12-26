//! Command, combobox, calendar, chart and sidebar: their pure models and
//! rendered state.

use dioxus::prelude::*;
use rv2_shadcn::components::calendar::{Calendar, CalendarMode, DateRange, key_move};
use rv2_shadcn::components::chart::*;
use rv2_shadcn::components::combobox::*;
use rv2_shadcn::components::command::*;
use rv2_shadcn::components::sidebar::*;
use rv2_shadcn::dom::{live_handles, take_cookie_writes};
use rv2_shadcn::primitives::chart::{area_path, nice_max, points, series_style};
use rv2_shadcn::primitives::date::{
    Date, days_in_month, is_leap_year, iso_week, month_grid, weekday,
};
use rv2_shadcn::primitives::filter::{rank, score};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn d(year: i32, month: u32, day: u32) -> Date {
    Date::new(year, month, day).expect("valid date")
}

#[test]
fn leap_years_follow_the_gregorian_rule() {
    assert!(is_leap_year(2024));
    assert!(!is_leap_year(2023));
    assert!(!is_leap_year(1900));
    assert!(is_leap_year(2000));
    assert_eq!(days_in_month(2024, 2), 29);
    assert_eq!(days_in_month(2026, 2), 28);
    assert_eq!(days_in_month(2026, 4), 30);
    assert_eq!(days_in_month(2026, 12), 31);
    assert!(Date::new(2026, 2, 29).is_none());
}

#[test]
fn weekdays_match_known_dates() {
    assert_eq!(weekday(1970, 1, 1), 4, "Thursday");
    assert_eq!(weekday(2000, 1, 1), 6, "Saturday");
    assert_eq!(weekday(2026, 12, 23), 3, "Wednesday");
    assert_eq!(weekday(2024, 2, 29), 4, "Thursday");
}

#[test]
fn iso_weeks_handle_year_boundaries() {
    assert_eq!(iso_week(d(2026, 1, 1)), (2026, 1));
    assert_eq!(iso_week(d(2021, 1, 3)), (2020, 53));
    assert_eq!(iso_week(d(2024, 12, 30)), (2025, 1));
    assert_eq!(iso_week(d(2026, 12, 23)), (2026, 52));
}

#[test]
fn day_arithmetic_round_trips() {
    assert_eq!(d(2024, 2, 28).add_days(1), d(2024, 2, 29));
    assert_eq!(d(2026, 12, 31).add_days(1), d(2027, 1, 1));
    assert_eq!(d(2026, 1, 31).add_months(1), d(2026, 2, 28));
    assert_eq!(d(2026, 1, 15).add_months(-1), d(2025, 12, 15));
    assert_eq!(Date::from_days(d(1999, 7, 4).to_days()), d(1999, 7, 4));
    assert_eq!(Date::parse("2026-12-23"), Some(d(2026, 12, 23)));
    assert_eq!(Date::parse("2026-13-01"), None);
}

#[test]
fn the_month_grid_covers_whole_weeks() {
    let grid = month_grid(d(2026, 12, 1), 0);
    assert_eq!(grid[0][0], d(2026, 11, 29), "starts on the Sunday before");
    assert_eq!(grid.len(), 5);
    assert_eq!(grid.last().unwrap()[6], d(2027, 1, 2));
    let monday = month_grid(d(2026, 12, 1), 1);
    assert_eq!(monday[0][0], d(2026, 11, 30));
}

#[test]
fn calendar_keys_move_by_day_week_and_month() {
    let day = d(2026, 12, 23);
    assert_eq!(key_move(day, "ArrowRight", 0), Some(d(2026, 12, 24)));
    assert_eq!(key_move(day, "ArrowUp", 0), Some(d(2026, 12, 16)));
    assert_eq!(key_move(day, "PageDown", 0), Some(d(2027, 1, 23)));
    assert_eq!(key_move(day, "Home", 0), Some(d(2026, 12, 20)));
    assert_eq!(key_move(day, "End", 1), Some(d(2026, 12, 27)));
    assert_eq!(key_move(day, "x", 0), None);
}

#[test]
fn a_range_picks_from_then_to_and_swaps() {
    let range = DateRange::default().pick(d(2026, 1, 10));
    assert_eq!(range.to, None);
    let range = range.pick(d(2026, 1, 5));
    assert_eq!(
        (range.from, range.to),
        (Some(d(2026, 1, 5)), Some(d(2026, 1, 10)))
    );
    let range = range.pick(d(2026, 2, 1));
    assert_eq!((range.from, range.to), (Some(d(2026, 2, 1)), None));
}

#[test]
fn a_calendar_marks_the_selected_day_and_has_one_tab_stop() {
    let html = render(|| {
        rsx! { Calendar { selected: Some(Date { year: 2026, month: 12, day: 23 }) } }
    });
    assert!(html.contains("December 2026"), "{html}");
    assert!(html.contains(r#"role="grid""#), "{html}");
    assert_eq!(
        html.matches("data-selected-single=true").count(),
        1,
        "{html}"
    );
    assert_eq!(html.matches(r#"tabindex="0""#).count(), 1, "{html}");
}

#[test]
fn a_range_calendar_marks_start_middle_and_end() {
    let html = render(|| {
        rsx! {
            Calendar {
                mode: CalendarMode::Range,
                range: DateRange { from: Date::new(2026, 12, 2), to: Date::new(2026, 12, 4) },
            }
        }
    });
    assert_eq!(html.matches("data-range-start=true").count(), 1, "{html}");
    assert_eq!(html.matches("data-range-middle=true").count(), 1, "{html}");
    assert_eq!(html.matches("data-range-end=true").count(), 1, "{html}");
}

#[test]
fn command_scores_rank_prefixes_over_substrings_over_subsequences() {
    let none: Vec<String> = Vec::new();
    assert_eq!(score("Calendar", &none, ""), 1.0);
    assert!(score("Calendar", &none, "cal") > score("Search emoji", &none, "em"));
    assert!(score("Search emoji", &none, "emo") > score("Lemonade", &none, "emo"));
    assert!(score("Calculator", &none, "clc") > 0.0);
    assert_eq!(score("Calendar", &none, "xyz"), 0.0);
    assert!(score("Profile", &["account".to_string()], "acc") > 0.0);
    let items: Vec<(String, Vec<String>)> = ["Lemonade", "Emoji", "Calendar"]
        .iter()
        .map(|text| (text.to_string(), Vec::new()))
        .collect();
    assert_eq!(rank(&items, "em"), vec![1, 0]);
}

#[test]
fn a_command_hides_items_that_do_not_match() {
    let html = render(|| {
        rsx! {
            Command {
                CommandInput { placeholder: "Search" }
                CommandList {
                    CommandEmpty { "No results." }
                    CommandGroup { heading: "Suggestions",
                        CommandItem { value: "Calendar", "Calendar" }
                        CommandItem { value: "Calculator", "Calculator" }
                    }
                }
            }
        }
    });
    assert!(html.contains(r#"role="combobox""#), "{html}");
    assert_eq!(html.matches(r#"role="option""#).count(), 2, "{html}");
    assert!(!html.contains("No results."), "{html}");
}

#[test]
fn chart_keys_and_colours_are_validated() {
    assert!(valid_key("desktop"));
    assert!(valid_key("chart-2"));
    assert!(!valid_key("Desktop"));
    assert!(!valid_key("a;b"));
    for color in [
        "var(--chart-1)",
        "#2563eb",
        "#fff",
        "oklch(0.6 0.2 250)",
        "rgb(10 20 30 / 50%)",
        "hsl(220 90% 50%)",
    ] {
        assert!(valid_color(color), "{color}");
    }
    for color in [
        "url(https://x.test/a.png)",
        "red",
        "var(--a) url(x)",
        "rgb(1,2,3)",
        "#12",
        "oklch(a)",
        "expression(1)",
    ] {
        assert!(!valid_color(color), "{color}");
    }
    assert_eq!(
        series_style([
            ("desktop", "#2563eb"),
            ("mobile", "url(x)"),
            ("Bad Key", "#000")
        ]),
        "--color-desktop: #2563eb; --color-mobile: var(--sh-color-chart-1);"
    );
}

#[test]
fn chart_geometry_scales_to_the_box() {
    let line = points(&[0.0, 50.0, 100.0], 100.0, 200.0, 100.0);
    assert_eq!(line, vec![(0.0, 100.0), (100.0, 50.0), (200.0, 0.0)]);
    assert_eq!(
        area_path(&line, 100.0),
        "M0,100 L100,50 L200,0 L200,100 L0,100 Z"
    );
    assert_eq!(nice_max([73.0, 12.0]), 100.0);
    assert_eq!(nice_max([180.0]), 200.0);
}

#[test]
fn an_area_chart_renders_in_ssr() {
    let html = render(|| {
        let config = vec![
            ChartSeries::new("desktop", "Desktop", "var(--sh-color-chart-1)"),
            ChartSeries::new("mobile", "Mobile", "url(evil)"),
        ];
        let data = vec![
            ChartRow {
                label: "Jan".into(),
                values: vec![("desktop".into(), 186.0), ("mobile".into(), 80.0)],
            },
            ChartRow {
                label: "Feb".into(),
                values: vec![("desktop".into(), 305.0), ("mobile".into(), 200.0)],
            },
        ];
        rsx! {
            ChartContainer { config,
                AreaChart { data, keys: vec!["mobile".into(), "desktop".into()], stacked: true }
                ChartLegend { ChartLegendContent {} }
            }
        }
    });
    assert!(
        html.contains("--color-desktop: var(--sh-color-chart-1);"),
        "{html}"
    );
    assert!(
        html.contains("--color-mobile: var(--sh-color-chart-1);"),
        "url refused: {html}"
    );
    assert!(!html.contains("url(evil)"), "{html}");
    assert_eq!(html.matches("<path").count(), 2, "{html}");
    assert!(html.contains(r#"data-series="desktop""#), "{html}");
    assert!(html.contains("Jan"), "{html}");
}

#[test]
fn the_sidebar_cookie_has_an_exact_shape() {
    assert_eq!(
        cookie_value(true),
        "sidebar_state=true; path=/; max-age=604800"
    );
    assert_eq!(
        cookie_value(false),
        "sidebar_state=false; path=/; max-age=604800"
    );
    assert_eq!(parse_cookie("a=1; sidebar_state=false; b=2"), Some(false));
    assert_eq!(parse_cookie("sidebar_state=true"), Some(true));
    for malformed in [
        "sidebar_state=TRUE",
        "sidebar_state=1",
        "sidebar_state=",
        "sidebar_state",
        "x_sidebar_state=true",
        "",
    ] {
        assert_eq!(parse_cookie(malformed), None, "{malformed:?}");
    }
}

#[test]
fn the_toggle_shortcut_is_cmd_or_ctrl_b() {
    assert!(is_toggle_shortcut("b", true, false));
    assert!(is_toggle_shortcut("b", false, true));
    assert!(!is_toggle_shortcut("b", false, false));
    assert!(!is_toggle_shortcut("c", true, false));
}

fn sidebar_app() -> Element {
    rsx! {
        SidebarProvider {
            Sidebar { collapsible: SidebarCollapsible::Icon,
                SidebarContent {
                    SidebarMenu {
                        SidebarMenuItem { SidebarMenuButton { is_active: true, "Home" } }
                    }
                }
            }
            SidebarInset { SidebarTrigger {} }
        }
    }
}

#[test]
fn a_sidebar_without_persist_writes_no_cookie_and_releases_its_listeners() {
    take_cookie_writes();
    let before = live_handles();
    let mut dom = VirtualDom::new(sidebar_app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains(r#"data-state="expanded""#), "{html}");
    assert!(html.contains("--sh-sidebar-width: 16rem"), "{html}");
    assert!(html.contains("data-active=true"), "{html}");
    assert_eq!(live_handles(), before + 2, "shortcut and media listeners");
    drop(dom);
    assert_eq!(live_handles(), before);
    assert!(take_cookie_writes().is_empty());
}

#[test]
fn a_collapsed_icon_sidebar_reports_its_collapsible() {
    let html = render(|| {
        rsx! {
            SidebarProvider { default_open: false,
                Sidebar { collapsible: SidebarCollapsible::Icon, SidebarContent {} }
            }
        }
    });
    assert!(html.contains(r#"data-state="collapsed""#), "{html}");
    assert!(html.contains(r#"data-collapsible="icon""#), "{html}");
}

#[test]
fn a_combobox_filters_its_options() {
    let html = render(|| {
        rsx! {
            Combobox { default_value: vec!["next".to_string()],
                ComboboxInput { placeholder: "Framework" }
                ComboboxContent {
                    ComboboxList {
                        ComboboxItem { value: "next", label: "Next.js", "Next.js" }
                        ComboboxItem { value: "remix", label: "Remix", "Remix" }
                    }
                    ComboboxEmpty { "Nothing found." }
                }
            }
        }
    });
    assert!(html.contains(r#"role="combobox""#), "{html}");
    assert_eq!(html.matches(r#"role="option""#).count(), 2, "{html}");
    assert!(
        html.contains(r#"value="Next.js""#) || html.contains(r#"value="next""#),
        "chosen value shown: {html}"
    );
}

#[test]
fn chart_tick_labels_sit_outside_the_stretched_surface() {
    let html = render(|| {
        let config = vec![ChartSeries::new(
            "desktop",
            "Desktop",
            "var(--sh-color-chart-1)",
        )];
        let data = ["Jan", "Feb", "Mar"]
            .iter()
            .map(|label| ChartRow {
                label: (*label).into(),
                values: vec![("desktop".into(), 10.0)],
            })
            .collect::<Vec<_>>();
        rsx! {
            ChartContainer { config,
                AreaChart { data, keys: vec!["desktop".into()] }
            }
        }
    });
    let start = html
        .find(r#"data-slot="chart-surface""#)
        .expect("a surface");
    let surface = &html[start..start + html[start..].find("</svg>").expect("closed")];
    assert!(
        surface.contains(r#"preserveAspectRatio="none""#),
        "{surface}"
    );
    assert!(
        !surface.contains("<text"),
        "text inside the stretched surface: {surface}"
    );
    for label in ["Jan", "Feb", "Mar"] {
        assert!(
            !surface.contains(label),
            "{label} inside the surface: {surface}"
        );
    }
    let axis = &html[html.find(r#"data-slot="chart-axis""#).expect("an axis")..];
    let at = |label: &str| axis.find(&format!(">{label}<")).expect(label);
    assert!(at("Jan") < at("Feb") && at("Feb") < at("Mar"), "{axis}");
    assert!(
        axis.contains("translateX(0%)"),
        "first label pinned inside: {axis}"
    );
    assert!(
        axis.contains("translateX(-50%)"),
        "middle label centred: {axis}"
    );
    assert!(
        axis.contains("translateX(-100%)"),
        "last label pinned inside: {axis}"
    );
}
