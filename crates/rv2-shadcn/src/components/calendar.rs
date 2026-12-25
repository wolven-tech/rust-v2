//! shadcn's `calendar` (`react-day-picker`): a month grid for choosing a day
//! or a range, on [`crate::primitives::date`].
//!
//! The grid is a `role="grid"` table of day buttons with one tab stop.
//! ArrowLeft/ArrowRight move a day, ArrowUp/ArrowDown a week, Page Up/Down a
//! month, Home and End to the week's ends; Enter or Space chooses.
//!
//! Port losses: dropdown captions, several months side by side, disabled-day
//! matchers and locales other than English are not ported.

use dioxus::prelude::*;

use super::button::{ButtonSize, ButtonVariant, button_variants};
use crate::class::{join, merge};
use crate::dom;
use crate::icons::{ChevronLeftIcon, ChevronRightIcon};
pub use crate::primitives::date::Date;
use crate::primitives::date::{MONTHS, WEEKDAYS, month_grid};

/// Choosing one day or a range.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalendarMode {
    #[default]
    Single,
    Range,
}

/// A chosen range; `to` is empty while the second end is pending.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DateRange {
    pub from: Option<Date>,
    pub to: Option<Date>,
}

impl DateRange {
    /// The range after a click on `day`: a first click sets `from`, a second
    /// sets `to` (swapping if earlier), a third starts again.
    pub fn pick(self, day: Date) -> Self {
        match (self.from, self.to) {
            (Some(from), None) if day >= from => Self {
                from: Some(from),
                to: Some(day),
            },
            (Some(from), None) => Self {
                from: Some(day),
                to: Some(from),
            },
            _ => Self {
                from: Some(day),
                to: None,
            },
        }
    }
}

/// The day focus moves to from `day` on `key`, or `None` for other keys.
/// `week_start` is 0 for Sunday, 1 for Monday.
pub fn key_move(day: Date, key: &str, week_start: u32) -> Option<Date> {
    let column = (day.weekday() + 7 - week_start) % 7;
    match key {
        "ArrowLeft" => Some(day.add_days(-1)),
        "ArrowRight" => Some(day.add_days(1)),
        "ArrowUp" => Some(day.add_days(-7)),
        "ArrowDown" => Some(day.add_days(7)),
        "PageUp" => Some(day.add_months(-1)),
        "PageDown" => Some(day.add_months(1)),
        "Home" => Some(day.add_days(-i64::from(column))),
        "End" => Some(day.add_days(6 - i64::from(column))),
        _ => None,
    }
}

/// A month grid for choosing a day or a date range.
#[component]
pub fn Calendar(
    #[props(default)] mode: CalendarMode,
    /// The chosen day in `Single` mode.
    #[props(default)]
    selected: Option<Date>,
    #[props(default)] on_select: Option<EventHandler<Date>>,
    /// The chosen range in `Range` mode.
    #[props(default)]
    range: DateRange,
    #[props(default)] on_range_select: Option<EventHandler<DateRange>>,
    /// The month shown first; the selection's month, or `today`'s, by default.
    #[props(default)]
    default_month: Option<Date>,
    /// Marks this day as today.
    #[props(default)]
    today: Option<Date>,
    #[props(default)] week_start: u32,
    #[props(default = true)] show_outside_days: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let start = default_month
        .or(selected)
        .or(range.from)
        .or(today)
        .unwrap_or(Date {
            year: 2026,
            month: 1,
            day: 1,
        });
    let mut month = use_signal(|| start.first_of_month());
    let mut focused = use_signal(|| selected.or(range.from).or(today).unwrap_or(start));
    let base = use_hook(|| dom::next_id("calendar"));
    let shown = month();
    let weeks = month_grid(shown, week_start);
    let caption = format!("{} {}", MONTHS[(shown.month - 1) as usize], shown.year);
    let nav = join(&[
        button_variants(ButtonVariant::Ghost, ButtonSize::Icon).as_str(),
        "sh:size-(--cell-size) sh:p-0 sh:select-none sh:aria-disabled:opacity-50",
    ]);
    let day_id = move |day: Date| format!("{base}-{day}");
    let ids = day_id.clone();
    let choose = move |day: Date| {
        match mode {
            CalendarMode::Single => {
                if let Some(handler) = on_select {
                    handler.call(day);
                }
            }
            CalendarMode::Range => {
                if let Some(handler) = on_range_select {
                    handler.call(range.pick(day));
                }
            }
        }
        focused.set(day);
    };
    rsx! {
        div {
            "data-slot": "calendar",
            class: merge(
                "sh:group/calendar sh:bg-background sh:p-3 sh:[--cell-size:--spacing(8)] sh:[[data-slot=card-content]_&]:bg-transparent sh:[[data-slot=popover-content]_&]:bg-transparent",
                &class,
            ),
            ..attributes,
            div { class: "sh:relative sh:flex sh:flex-col sh:gap-4 sh:md:flex-row",
                div { class: "sh:flex sh:w-full sh:flex-col sh:gap-4",
                    nav { class: "sh:absolute sh:inset-x-0 sh:top-0 sh:flex sh:w-full sh:items-center sh:justify-between sh:gap-1",
                        button {
                            r#type: "button",
                            "aria-label": "Go to the Previous Month",
                            class: "{nav}",
                            onclick: move |_| month.set(shown.add_months(-1)),
                            ChevronLeftIcon { class: "sh:size-4" }
                        }
                        button {
                            r#type: "button",
                            "aria-label": "Go to the Next Month",
                            class: "{nav}",
                            onclick: move |_| month.set(shown.add_months(1)),
                            ChevronRightIcon { class: "sh:size-4" }
                        }
                    }
                    div { class: "sh:flex sh:h-(--cell-size) sh:w-full sh:items-center sh:justify-center sh:px-(--cell-size)",
                        span { role: "status", "aria-live": "polite", class: "sh:select-none sh:text-sm sh:font-medium", "{caption}" }
                    }
                    table { role: "grid", "aria-label": "{caption}", class: "sh:w-full sh:border-collapse",
                        thead { "aria-hidden": "true",
                            tr { class: "sh:flex",
                                for column in 0..7u32 {
                                    th { key: "{column}", scope: "col", class: "sh:flex-1 sh:rounded-md sh:text-[0.8rem] sh:font-normal sh:text-muted-foreground sh:select-none",
                                        {WEEKDAYS[((column + week_start) % 7) as usize]}
                                    }
                                }
                            }
                        }
                        tbody {
                            for week in weeks {
                                tr { key: "{week[0]}", class: "sh:mt-2 sh:flex sh:w-full",
                                    for day in week {
                                        DayCell {
                                            key: "{day}",
                                            day,
                                            id: ids(day),
                                            outside: day.month != shown.month,
                                            show_outside: show_outside_days,
                                            selected_single: mode == CalendarMode::Single && selected == Some(day),
                                            range_start: mode == CalendarMode::Range && range.from == Some(day),
                                            range_end: mode == CalendarMode::Range && range.to == Some(day),
                                            range_middle: mode == CalendarMode::Range
                                                && matches!((range.from, range.to), (Some(from), Some(to)) if from < day && day < to),
                                            today: today == Some(day),
                                            tab_stop: focused() == day,
                                            on_choose: choose,
                                            on_key: {
                                                let day_id = day_id.clone();
                                                move |(day, key): (Date, String)| {
                                                    if let Some(next) = key_move(day, &key, week_start) {
                                                        focused.set(next);
                                                        if next.first_of_month() != month.peek().first_of_month() {
                                                            month.set(next.first_of_month());
                                                        }
                                                        dom::focus(&day_id(next));
                                                    }
                                                }
                                            },
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DayCell(
    day: Date,
    id: String,
    outside: bool,
    show_outside: bool,
    selected_single: bool,
    range_start: bool,
    range_end: bool,
    range_middle: bool,
    today: bool,
    tab_stop: bool,
    on_choose: EventHandler<Date>,
    on_key: EventHandler<(Date, String)>,
) -> Element {
    let selected = selected_single || range_start || range_end || range_middle;
    let cell_class = join(&[
        "sh:group/day sh:relative sh:aspect-square sh:h-full sh:w-full sh:p-0 sh:text-center sh:select-none sh:[&:last-child[data-selected=true]_button]:rounded-r-md",
        if range_start {
            "sh:rounded-l-md sh:bg-accent"
        } else {
            ""
        },
        if range_end {
            "sh:rounded-r-md sh:bg-accent"
        } else {
            ""
        },
        if today {
            "sh:rounded-md sh:bg-accent sh:text-accent-foreground sh:data-[selected=true]:rounded-none"
        } else {
            ""
        },
        if outside {
            "sh:text-muted-foreground sh:aria-selected:text-muted-foreground"
        } else {
            ""
        },
    ]);
    if outside && !show_outside {
        return rsx! { td { role: "gridcell", class: "{cell_class}" } };
    }
    rsx! {
        td {
            role: "gridcell",
            "data-day": "{day}",
            "data-selected": selected,
            "data-today": today.then_some("true"),
            "data-outside": outside.then_some("true"),
            "aria-selected": selected.then_some("true"),
            class: "{cell_class}",
            button {
                r#type: "button",
                id: "{id}",
                tabindex: if tab_stop { "0" } else { "-1" },
                "data-day": "{day}",
                "data-selected-single": selected_single,
                "data-range-start": range_start,
                "data-range-end": range_end,
                "data-range-middle": range_middle,
                class: join(&[
                    button_variants(ButtonVariant::Ghost, ButtonSize::Icon).as_str(),
                    "sh:flex sh:aspect-square sh:size-auto sh:w-full sh:min-w-(--cell-size) sh:flex-col sh:gap-1 sh:leading-none sh:font-normal sh:group-data-[focused=true]/day:relative sh:group-data-[focused=true]/day:z-10 sh:group-data-[focused=true]/day:border-ring sh:group-data-[focused=true]/day:ring-[3px] sh:group-data-[focused=true]/day:ring-ring/50 sh:data-[range-end=true]:rounded-md sh:data-[range-end=true]:rounded-r-md sh:data-[range-end=true]:bg-primary sh:data-[range-end=true]:text-primary-foreground sh:data-[range-middle=true]:rounded-none sh:data-[range-middle=true]:bg-accent sh:data-[range-middle=true]:text-accent-foreground sh:data-[range-start=true]:rounded-md sh:data-[range-start=true]:rounded-l-md sh:data-[range-start=true]:bg-primary sh:data-[range-start=true]:text-primary-foreground sh:data-[selected-single=true]:bg-primary sh:data-[selected-single=true]:text-primary-foreground sh:dark:hover:text-accent-foreground sh:[&>span]:text-xs sh:[&>span]:opacity-70",
                ]),
                onclick: move |_| on_choose.call(day),
                onkeydown: move |event: KeyboardEvent| {
                    let key = event.key().to_string();
                    if key == "Enter" || key == " " {
                        event.prevent_default();
                        on_choose.call(day);
                    } else if key_move(day, &key, 0).is_some() {
                        event.prevent_default();
                        on_key.call((day, key));
                    }
                },
                "{day.day}"
            }
        }
    }
}
