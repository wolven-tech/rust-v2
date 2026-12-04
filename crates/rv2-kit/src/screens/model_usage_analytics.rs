//! Model usage analytics: which AI models a project's agents used, how many runs and tokens each
//! consumed, what it cost, and how often runs succeeded.
//!
//! A strip of four headline figures sits above one multi-line chart of tokens per day, whose legend
//! toggles lines, and a table whose rows isolate one model.
//!
//! Design choice: the strip, chart and table all derive from `models`, so the most used model in
//! the strip is the table row with the largest token total.
//! Design choice: the chart is drawn here, not with `SeriesTrendChart`, because legend toggles, row
//! isolation and hover fades each act on single lines, which that component does not carry.
//! Design choice: `ModelFeed::ForPeriod` is called on every render with the active period, so the
//! figures and the chart change together.
//! Design choice: a custom range applies once both dates parse; until then the last applied period
//! stays in force.
//! Design choice: `Earlier::success_rate` is added to the spec's `previous`, which lists runs and
//! tokens only. Without it the strip's success change has no prior rate and is not shown.
//! Design choice: "View all" resets the legend and the row isolation; the spec names no destination.
//! Design choice: "Runs" calls `on_navigate("Runs")`; the spec does not say what it opens.
//! Design choice: lines stay in the DOM and fade by opacity, so hiding and showing animates.
//! Not implemented: number tweening between periods. Values change at once.
//! Not implemented: bar growth from the spec's motion section, since this screen draws no bars.
//! Not implemented: touch drag of the sidebar edge. The edge takes pointer drag and arrow keys.
//! Browser checks: period change re-reads models and redraws the chart; the legend refuses to hide
//! the last shown line; a row press isolates and a second press restores; arrow keys step the chart
//! and announce the day; Escape closes the project list and the custom range and returns focus; the
//! sidebar drags and collapses; no horizontal page overflow at 390px; both themes.

use dioxus::prelude::*;
pub use rv2_affect::date_picker::Day;

mod figures;
mod view;

pub use figures::{
    ChangeUnit, DayTokens, Delta, Earlier, Headline, LineColor, Model, ModelFeed, PERIOD_MENU,
    Period, ProjectOption, Setup, Tab, apply_draft, axis_marks, can_toggle, chart_days, delta,
    drawn_lines, earlier_headline, headline, long_day, most_used, parse_iso, percent_change,
    period_index, point_change, preset, relative_time, short_day, toggle_line,
};
use figures::{initials, money, percent_text};
use view::{LegendView, RowView, chart_view, rows_view};

use crate::components::series_trend_chart::{IndexMove, compact_number, group_digits, step_index};
use crate::internal::{KIT_CSS, class_list, focus_after_frame, focus_id, next_id, use_now_ms};

const CSS: Asset = asset!("/assets/model-usage-analytics.css");

/// Sidebar entries in order. The third is current until the reader picks another.
pub const NAV_ITEMS: [&str; 5] = ["Overview", "Agents", "Model usage", "Runs", "Tools"];
const CURRENT_NAV: usize = 2;
const NAV_MIN: f64 = 168.0;
const NAV_MAX: f64 = 360.0;
#[component]
fn DeltaBadge(delta: Delta) -> Element {
    rsx! {
        span { class: "kit-mua__delta", "data-sign": "{delta.sign}",
            span { "aria-hidden": "true", "{delta.visible}" }
            span { class: "kit-sr", "{delta.words}" }
        }
    }
}

/// Model usage page: headline strip, a per-day token chart with a legend, and a models table, with
/// loading and empty states.
#[component]
pub fn ModelUsageAnalytics(
    #[props(default = "Helpdesk Assist".to_string(), into)] project: String,
    #[props(default)] projects: Vec<ProjectOption>,
    models: ModelFeed,
    today: Day,
    #[props(default = Period::Last14)] initial_period: Period,
    #[props(default = "Acme Labs".to_string(), into)] workspace: String,
    #[props(default = "Mina Okafor".to_string(), into)] user_name: String,
    #[props(default = "$".to_string(), into)] currency_symbol: String,
    #[props(default)] shared_folders: u32,
    #[props(default)] setup: Option<Setup>,
    #[props(default)] loading: bool,
    #[props(default)] empty: bool,
    #[props(default)] clock_ms: Option<u64>,
    #[props(default, into)] class_name: String,
    #[props(default)] on_tab: EventHandler<Tab>,
    #[props(default)] on_export: EventHandler<Period>,
    #[props(default)] on_navigate: EventHandler<String>,
    #[props(default)] on_project_change: EventHandler<String>,
    #[props(default)] on_settings: EventHandler<()>,
) -> Element {
    let base = use_hook(|| format!("kit-mua-{}", next_id()));
    let now = use_now_ms(clock_ms, 30_000);
    let project_options: Vec<ProjectOption> = if projects.is_empty() {
        vec![ProjectOption {
            name: project.clone(),
            sub: None,
        }]
    } else {
        projects
    };
    let mut project_now = use_signal(|| project.clone());
    let mut project_open = use_signal(|| false);
    let mut period = use_signal(|| initial_period);
    let mut menu_open = use_signal(|| false);
    let mut menu_index = use_signal(|| 0_usize);
    let mut custom_open = use_signal(|| false);
    let mut draft_from = use_signal(String::new);
    let mut draft_to = use_signal(String::new);
    let mut flags = use_signal(Vec::<bool>::new);
    let mut isolated = use_signal(|| None::<usize>);
    let mut hover_line = use_signal(|| None::<usize>);
    let mut cursor = use_signal(|| None::<usize>);
    let mut tip_open = use_signal(|| false);
    let mut announce = use_signal(String::new);
    let mut active_tab = use_signal(Tab::default);
    let mut active_nav = use_signal(|| CURRENT_NAV);
    let mut nav_open = use_signal(|| false);
    let mut nav_collapsed = use_signal(|| false);
    let mut nav_width = use_signal(|| 232.0_f64);
    let mut dragging = use_signal(|| false);
    let mut notice_gone = use_signal(|| false);

    let mut open_custom = move || {
        match period() {
            Period::Custom { from, to } => {
                draft_from.set(from.iso());
                draft_to.set(to.iso());
            }
            _ => {
                draft_from.set(String::new());
                draft_to.set(String::new());
            }
        }
        custom_open.set(true);
    };

    let base_id = |suffix: &str| format!("{base}-{suffix}");
    let project_btn = base_id("project");
    let project_list = base_id("projects");
    let period_btn = base_id("period");
    let period_list = base_id("periods");
    let menu_btn = base_id("menu");
    let from_id = base_id("from");
    let to_id = base_id("to");
    let nav_id = base_id("nav");
    let body_id = base_id("navbody");

    let feed = models;
    let current = period();
    let models: Vec<Model> = match &feed {
        ModelFeed::Fixed(list) => list.clone(),
        ModelFeed::ForPeriod(read) => read.call(current),
    };
    let count = models.len();
    let mut hidden_now = flags();
    hidden_now.resize(count, false);
    let isolated_now = isolated().filter(|i| *i < count);
    let drawn_now = drawn_lines(&hidden_now, isolated_now);

    let totals = headline(&models);
    let earlier = earlier_headline(&models);
    let figures = !loading && !empty && !models.is_empty();
    let dash = "–".to_string();
    let runs_text = if figures {
        group_digits(totals.runs)
    } else {
        dash.clone()
    };
    let tokens_text = if figures {
        compact_number(totals.tokens)
    } else {
        dash.clone()
    };
    let success_text = if figures {
        percent_text(totals.success_rate)
    } else {
        dash.clone()
    };
    let cost_text = if figures {
        money(&currency_symbol, totals.cost)
    } else {
        dash.clone()
    };
    let top_text = if figures {
        most_used(&models)
            .map(|i| models[i].name.clone())
            .unwrap_or_else(|| dash.clone())
    } else {
        dash.clone()
    };
    let runs_delta =
        earlier.and_then(|e| delta(percent_change(totals.runs, e.runs), ChangeUnit::Percent));
    let tokens_delta =
        earlier.and_then(|e| delta(percent_change(totals.tokens, e.tokens), ChangeUnit::Percent));
    let success_delta = earlier.and_then(|e| e.success_rate).and_then(|s| {
        delta(
            Some(point_change(totals.success_rate, s)),
            ChangeUnit::Points,
        )
    });

    let end = current.end(today);
    let chart = chart_view(
        &models,
        &drawn_now,
        hover_line(),
        cursor(),
        tip_open(),
        end,
        today,
    );
    let days = chart.days;
    let lines = chart.lines;
    let ticks = chart.ticks;
    let hits = chart.hits;
    let spoken = chart.spoken;
    let dots = chart.dots;
    let tip = chart.tip;
    let scale_text = chart.scale_text;

    let legend: Vec<LegendView> = models
        .iter()
        .enumerate()
        .map(|(i, m)| LegendView {
            name: m.name.clone(),
            token: m.line_color.token(),
            pressed: !hidden_now[i],
            can: can_toggle(&hidden_now, i),
        })
        .collect();

    let rows: Vec<RowView> = if loading || empty {
        Vec::new()
    } else {
        rows_view(&models, &base, &currency_symbol, now, isolated_now)
    };
    let nav_style = format!("--mua-nav: {:.0}px;", nav_width());
    let frame_class = if nav_collapsed() {
        "kit-mua__frame is-collapsed"
    } else {
        "kit-mua__frame"
    };
    let (collapse_text, collapse_aria) = if nav_collapsed() {
        ("Show", "Show sidebar")
    } else {
        ("Hide", "Hide sidebar")
    };
    let notice_visible = shared_folders > 0 && !notice_gone();
    let notice_text = format!(
        "{shared_folders} {} shared with you.",
        if shared_folders == 1 {
            "folder is"
        } else {
            "folders are"
        }
    );
    let setup_pct = setup.map_or(0.0, |s| {
        if s.total == 0 {
            0.0
        } else {
            f64::from(s.done.min(s.total)) / f64::from(s.total) * 100.0
        }
    });
    let user_initials = initials(&user_name);
    let root_class = class_list("kit-mua", &class_name);

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section { class: "{root_class}", "aria-labelledby": "{base}-title",
            onkeydown: {
                let (project_btn, period_btn, menu_btn) =
                    (project_btn.clone(), period_btn.clone(), menu_btn.clone());
                move |event: KeyboardEvent| {
                    if !matches!(event.key(), Key::Escape) {
                        return;
                    }
                    if project_open() {
                        project_open.set(false);
                        focus_id(&project_btn);
                    } else if custom_open() {
                        custom_open.set(false);
                        focus_id(&period_btn);
                    } else if menu_open() {
                        menu_open.set(false);
                        focus_id(&period_btn);
                    } else if nav_open() {
                        nav_open.set(false);
                        focus_id(&menu_btn);
                    }
                }
            },
            onpointermove: move |event: PointerEvent| {
                if dragging() {
                    nav_width.set(event.client_coordinates().x.clamp(NAV_MIN, NAV_MAX));
                }
            },
            onpointerup: move |_| dragging.set(false),
            div { class: "{frame_class}", style: "{nav_style}",
                nav { id: "{nav_id}", class: "kit-mua__nav", "data-open": "{nav_open()}", "aria-label": "Sidebar",
                    div { class: "kit-mua__nav-top",
                        p { class: "kit-mua__ws", "{workspace}" }
                        button { class: "kit-mua__icon-btn kit-mua__collapse", r#type: "button",
                            "aria-expanded": "{!nav_collapsed()}", "aria-controls": "{body_id}",
                            "aria-label": "{collapse_aria}",
                            onclick: move |_| nav_collapsed.toggle(),
                            "{collapse_text}"
                        }
                    }
                    div { id: "{body_id}", class: "kit-mua__nav-body",
                        ul { class: "kit-mua__nav-list",
                            for (i, item) in NAV_ITEMS.iter().enumerate() {
                                li { key: "{item}",
                                    button { class: "kit-mua__nav-item", r#type: "button",
                                        "aria-current": if i == active_nav() { "page" } else { "false" },
                                        onclick: {
                                            let label = item.to_string();
                                            move |_| {
                                                active_nav.set(i);
                                                nav_open.set(false);
                                                on_navigate.call(label.clone());
                                            }
                                        },
                                        "{item}"
                                    }
                                }
                            }
                        }
                        if notice_visible {
                            div { class: "kit-mua__notice",
                                p { "{notice_text}" }
                                button { class: "kit-mua__btn", r#type: "button",
                                    "aria-label": "Dismiss shared folders notice",
                                    onclick: move |_| notice_gone.set(true),
                                    "Dismiss"
                                }
                            }
                        }
                        if let Some(s) = setup {
                            div { class: "kit-mua__setup",
                                p { class: "kit-mua__setup-title", "Getting started" }
                                div { class: "kit-mua__bar", role: "progressbar", "aria-valuemin": "0",
                                    "aria-valuemax": "{s.total}", "aria-valuenow": "{s.done}",
                                    "aria-valuetext": "{s.done} of {s.total} steps done",
                                    span { class: "kit-mua__bar-fill", style: "width: {setup_pct:.1}%;" }
                                }
                            }
                        }
                        div { class: "kit-mua__account",
                            span { class: "kit-mua__avatar", "aria-hidden": "true", "{user_initials}" }
                            span { class: "kit-mua__account-name", "{user_name}" }
                        }
                    }
                    span { class: "kit-mua__edge", role: "separator", tabindex: "0",
                        "aria-orientation": "vertical", "aria-label": "Resize sidebar",
                        "aria-valuemin": "168", "aria-valuemax": "360",
                        "aria-valuenow": "{nav_width():.0}",
                        onpointerdown: move |event: PointerEvent| {
                            event.prevent_default();
                            dragging.set(true);
                        },
                        onkeydown: move |event: KeyboardEvent| {
                            match event.key() {
                                Key::ArrowLeft => {
                                    event.prevent_default();
                                    nav_width.set((nav_width() - 8.0).max(NAV_MIN));
                                }
                                Key::ArrowRight => {
                                    event.prevent_default();
                                    nav_width.set((nav_width() + 8.0).min(NAV_MAX));
                                }
                                _ => {}
                            }
                        },
                    }
                }
                div { class: "kit-mua__main",
                    header { class: "kit-mua__head",
                        div { class: "kit-mua__title-row",
                            button { id: "{menu_btn}", class: "kit-mua__btn kit-mua__menu-btn", r#type: "button",
                                "aria-expanded": "{nav_open()}", "aria-controls": "{nav_id}",
                                onclick: move |_| nav_open.toggle(),
                                "Menu"
                            }
                            div { class: "kit-mua__project",
                                h1 { id: "{base}-title", class: "kit-mua__title",
                                    button { id: "{project_btn}", class: "kit-mua__project-btn", r#type: "button",
                                        "aria-expanded": "{project_open()}", "aria-controls": "{project_list}",
                                        onclick: move |_| project_open.toggle(),
                                        "{project_now()}"
                                        span { class: "kit-mua__caret", "aria-hidden": "true", "▾" }
                                    }
                                }
                                if project_open() {
                                    ul { id: "{project_list}", class: "kit-mua__projects", "aria-label": "Projects",
                                        for (i, option) in project_options.iter().enumerate() {
                                            li { key: "{i}",
                                                button { class: "kit-mua__project-item", r#type: "button",
                                                    "aria-current": if option.name == project_now() { "true" } else { "false" },
                                                    onclick: {
                                                        let name = option.name.clone();
                                                        let trigger = project_btn.clone();
                                                        move |_| {
                                                            project_now.set(name.clone());
                                                            project_open.set(false);
                                                            on_project_change.call(name.clone());
                                                            focus_id(&trigger);
                                                        }
                                                    },
                                                    span { class: "kit-mua__project-name", "{option.name}" }
                                                    if let Some(sub) = option.sub.clone() {
                                                        span { class: "kit-mua__project-sub", "{sub}" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "kit-mua__head-row",
                            div { class: "kit-mua__tabs", role: "tablist", "aria-label": "Sections",
                                for tab in Tab::ALL {
                                    button { key: "{tab.label()}", r#type: "button", role: "tab",
                                        class: if active_tab() == tab { "kit-mua__tab is-active" } else { "kit-mua__tab" },
                                        "aria-selected": "{active_tab() == tab}",
                                        onclick: move |_| {
                                            active_tab.set(tab);
                                            on_tab.call(tab);
                                        },
                                        "{tab.label()}"
                                    }
                                }
                            }
                            button { class: "kit-mua__btn", r#type: "button", onclick: move |_| on_settings.call(()), "Settings" }
                        }
                    }

                    div { class: "kit-mua__toolbar",
                        div { class: "kit-mua__period",
                            button { id: "{period_btn}", class: "kit-mua__btn kit-mua__period-btn", r#type: "button",
                                "aria-haspopup": "listbox", "aria-expanded": "{menu_open()}",
                                "aria-controls": "{period_list}",
                                onclick: {
                                    let list = period_list.clone();
                                    move |_| {
                                        if menu_open() {
                                            menu_open.set(false);
                                        } else {
                                            menu_index.set(period_index(current));
                                            menu_open.set(true);
                                            focus_after_frame(&list);
                                        }
                                    }
                                },
                                span { class: "kit-mua__period-label", "{current.label()}" }
                                span { class: "kit-mua__caret", "aria-hidden": "true", "▾" }
                            }
                            if menu_open() {
                                ul { id: "{period_list}", class: "kit-mua__menu", role: "listbox", tabindex: "-1",
                                    "aria-label": "Period", "aria-activedescendant": "{period_list}-{menu_index()}",
                                    onkeydown: {
                                        let (trigger, from) = (period_btn.clone(), from_id.clone());
                                        move |event: KeyboardEvent| {
                                            let last = PERIOD_MENU.len() - 1;
                                            match event.key() {
                                                Key::ArrowDown => {
                                                    event.prevent_default();
                                                    menu_index.set((menu_index() + 1).min(last));
                                                }
                                                Key::ArrowUp => {
                                                    event.prevent_default();
                                                    menu_index.set(menu_index().saturating_sub(1));
                                                }
                                                Key::Home => {
                                                    event.prevent_default();
                                                    menu_index.set(0);
                                                }
                                                Key::End => {
                                                    event.prevent_default();
                                                    menu_index.set(last);
                                                }
                                                Key::Enter => {
                                                    event.prevent_default();
                                                    menu_open.set(false);
                                                    match preset(menu_index()) {
                                                        Some(p) => {
                                                            period.set(p);
                                                            custom_open.set(false);
                                                            focus_id(&trigger);
                                                        }
                                                        None => {
                                                            open_custom();
                                                            focus_after_frame(&from);
                                                        }
                                                    }
                                                }
                                                _ => {}
                                            }
                                        }
                                    },
                                    for (i, label) in PERIOD_MENU.iter().enumerate() {
                                        li { key: "{i}", id: "{period_list}-{i}", role: "option",
                                            "aria-selected": "{i == menu_index()}",
                                            class: if i == menu_index() { "kit-mua__opt is-active" } else { "kit-mua__opt" },
                                            onclick: {
                                                let (trigger, from) = (period_btn.clone(), from_id.clone());
                                                move |_| {
                                                    menu_open.set(false);
                                                    match preset(i) {
                                                        Some(p) => {
                                                            period.set(p);
                                                            custom_open.set(false);
                                                            focus_id(&trigger);
                                                        }
                                                        None => {
                                                            open_custom();
                                                            focus_after_frame(&from);
                                                        }
                                                    }
                                                }
                                            },
                                            "{label}"
                                        }
                                    }
                                }
                            }
                        }
                        button { class: "kit-mua__btn", r#type: "button", onclick: move |_| on_navigate.call("Runs".to_string()), "Runs" }
                        button { class: "kit-mua__btn kit-mua__btn--primary", r#type: "button", onclick: move |_| on_export.call(current), "Export" }
                    }
                    if custom_open() {
                        div { class: "kit-mua__custom", role: "dialog", "aria-label": "Custom range",
                            label { class: "kit-mua__field",
                                span { "From" }
                                input { id: "{from_id}", class: "kit-mua__date", r#type: "date", value: "{draft_from()}",
                                    oninput: move |event: FormEvent| {
                                        let from = event.value();
                                        if let Some(p) = apply_draft(&from, &draft_to()) {
                                            period.set(p);
                                        }
                                        draft_from.set(from);
                                    },
                                }
                            }
                            label { class: "kit-mua__field",
                                span { "To" }
                                input { id: "{to_id}", class: "kit-mua__date", r#type: "date", value: "{draft_to()}",
                                    oninput: move |event: FormEvent| {
                                        let to = event.value();
                                        if let Some(p) = apply_draft(&draft_from(), &to) {
                                            period.set(p);
                                        }
                                        draft_to.set(to);
                                    },
                                }
                            }
                            p { class: "kit-mua__hint", "The range applies when both dates are set." }
                        }
                    }

                    section { class: "kit-mua__strip", "aria-label": "Key numbers", "aria-busy": "{loading}",
                        article { class: "kit-mua__stat",
                            div { class: "kit-mua__stat-label", span { "Agent runs" } }
                            if loading {
                                span { class: "kit-mua__ph kit-mua__ph--big" }
                            } else {
                                span { class: "kit-mua__stat-value", "{runs_text}" }
                            }
                            if !figures && !loading {
                                span { class: "kit-sr", "No runs yet" }
                            }
                            if let Some(d) = runs_delta.clone().filter(|_| figures) {
                                DeltaBadge { delta: d }
                            }
                        }
                        article { class: "kit-mua__stat",
                            div { class: "kit-mua__stat-label", span { "Success rate" } }
                            if loading {
                                span { class: "kit-mua__ph kit-mua__ph--big" }
                            } else {
                                span { class: "kit-mua__stat-value", "{success_text}" }
                            }
                            if let Some(d) = success_delta.clone().filter(|_| figures) {
                                DeltaBadge { delta: d }
                            }
                        }
                        article { class: "kit-mua__stat",
                            div { class: "kit-mua__stat-label",
                                span { "Tokens used" }
                                if !loading {
                                    span { class: "kit-mua__stat-note", "Cost {cost_text}" }
                                }
                            }
                            if loading {
                                span { class: "kit-mua__ph kit-mua__ph--big" }
                            } else {
                                span { class: "kit-mua__stat-value", "{tokens_text}" }
                            }
                            if let Some(d) = tokens_delta.clone().filter(|_| figures) {
                                DeltaBadge { delta: d }
                            }
                        }
                        article { class: "kit-mua__stat",
                            div { class: "kit-mua__stat-label", span { "Most used model" } }
                            if loading {
                                span { class: "kit-mua__ph kit-mua__ph--big" }
                            } else {
                                span { class: "kit-mua__stat-value is-text", "{top_text}" }
                            }
                        }
                    }

                    section { class: "kit-mua__card", "aria-labelledby": "{base}-chart", "aria-busy": "{loading}",
                        div { class: "kit-mua__card-head",
                            div {
                                h2 { id: "{base}-chart", class: "kit-mua__card-title", "Tokens by model" }
                                p { class: "kit-mua__total",
                                    if loading {
                                        span { class: "kit-mua__ph kit-mua__ph--line" }
                                    } else {
                                        strong { "{tokens_text}" }
                                        " tokens this period"
                                    }
                                    if let Some(d) = tokens_delta.clone().filter(|_| figures) {
                                        DeltaBadge { delta: d }
                                    }
                                }
                            }
                            button { class: "kit-mua__btn", r#type: "button",
                                onclick: move |_| {
                                    flags.set(Vec::new());
                                    isolated.set(None);
                                },
                                "View all"
                            }
                        }
                        div { class: "kit-mua__legend", role: "group", "aria-label": "Lines shown",
                            for (i, item) in legend.iter().enumerate() {
                                button { key: "{i}", class: "kit-mua__legend-item", r#type: "button",
                                    "data-line": "{item.token}", "aria-pressed": "{item.pressed}",
                                    disabled: !item.can,
                                    onclick: move |_| {
                                        let mut next = flags();
                                        next.resize(count, false);
                                        if toggle_line(&mut next, i) {
                                            flags.set(next);
                                            isolated.set(None);
                                        }
                                    },
                                    onmouseenter: move |_| hover_line.set(Some(i)),
                                    onmouseleave: move |_| hover_line.set(None),
                                    span { class: "kit-mua__swatch", "aria-hidden": "true" }
                                    "{item.name}"
                                }
                            }
                        }
                        div { class: "kit-mua__plot-scroll",
                            if loading {
                                span { class: "kit-mua__ph kit-mua__ph--plot" }
                            } else if days == 0 || empty {
                                div { class: "kit-mua__empty-plot", "No runs have happened yet in this period." }
                            } else {
                                div { class: "kit-mua__chart",
                                    div { id: "{base}-plot", class: "kit-mua__plot", role: "group", tabindex: "0",
                                        "aria-label": "Tokens by model, per day", "aria-describedby": "{base}-help",
                                        onfocus: {
                                            let spoken = spoken.clone();
                                            move |_| {
                                                if cursor().is_none() && days > 0 {
                                                    cursor.set(Some(days - 1));
                                                    tip_open.set(true);
                                                    announce.set(spoken[days - 1].clone());
                                                }
                                            }
                                        },
                                        onkeydown: {
                                            let spoken = spoken.clone();
                                            move |event: KeyboardEvent| {
                                                let movement = match event.key() {
                                                    Key::ArrowLeft => Some(IndexMove::Prev),
                                                    Key::ArrowRight => Some(IndexMove::Next),
                                                    Key::Home => Some(IndexMove::First),
                                                    Key::End => Some(IndexMove::Last),
                                                    Key::Escape => {
                                                        tip_open.set(false);
                                                        None
                                                    }
                                                    _ => None,
                                                };
                                                if let Some(movement) = movement {
                                                    event.prevent_default();
                                                    if let Some(next) = step_index(cursor(), days, movement) {
                                                        cursor.set(Some(next));
                                                        tip_open.set(true);
                                                        announce.set(spoken[next].clone());
                                                    }
                                                }
                                            }
                                        },
                                        onmouseleave: move |_| {
                                            cursor.set(None);
                                            tip_open.set(false);
                                        },
                                        svg { class: "kit-mua__svg", view_box: "0 0 100 100", preserve_aspect_ratio: "none", "aria-hidden": "true",
                                            for (li, line) in lines.iter().enumerate() {
                                                polyline { key: "{li}", class: "kit-mua__line", "data-line": "{line.token}",
                                                    "data-drawn": "{line.drawn}", "data-faded": "{line.faded}",
                                                    points: "{line.points}" }
                                            }
                                        }
                                        for (i, style) in hits.iter().enumerate() {
                                            span { key: "{i}", class: "kit-mua__hit", style: "{style}",
                                                onmouseenter: move |_| {
                                                    cursor.set(Some(i));
                                                    tip_open.set(true);
                                                },
                                            }
                                        }
                                        for (di, dot) in dots.iter().enumerate() {
                                            span { key: "{di}", class: "kit-mua__dot", "data-line": "{dot.token}", style: "{dot.style}" }
                                        }
                                        if let Some(tip) = tip {
                                            div { class: "kit-mua__tip", "data-edge": "{tip.edge}", style: "{tip.style}",
                                                p { class: "kit-mua__tip-day", "{tip.heading}" }
                                                ul {
                                                    for (name, value, token) in tip.rows.iter() {
                                                        li { key: "{name}",
                                                            span { class: "kit-mua__swatch", "data-line": "{token}", "aria-hidden": "true" }
                                                            span { "{name}" }
                                                            strong { "{value}" }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        span { class: "kit-mua__scale", "aria-hidden": "true", "{scale_text}" }
                                    }
                                    div { class: "kit-mua__xaxis", "aria-hidden": "true",
                                        for tick in ticks.iter() {
                                            span { key: "{tick.text}", class: "kit-mua__tick {tick.pos}", style: "{tick.style}", "{tick.text}" }
                                        }
                                    }
                                    p { id: "{base}-help", class: "kit-sr",
                                        "Use the Left and Right arrow keys to step through the days. Each step announces the day and each shown line's value."
                                    }
                                }
                            }
                        }
                    }

                    section { class: "kit-mua__card", "aria-labelledby": "{base}-models", "aria-busy": "{loading}",
                        div { class: "kit-mua__card-head",
                            h2 { id: "{base}-models", class: "kit-mua__card-title", "Models" }
                            p { class: "kit-mua__hint", "Press a row to show only its line. Press it again to show every line." }
                        }
                        if empty && !loading {
                            p { class: "kit-mua__note", "No model has been used in this period yet." }
                        }
                        div { class: "kit-mua__table-wrap",
                            table { class: "kit-mua__table", role: "grid", "aria-labelledby": "{base}-models",
                                thead {
                                    tr {
                                        th { scope: "col", "Model" }
                                        th { scope: "col", class: "kit-mua__num", "Runs" }
                                        th { scope: "col", class: "kit-mua__num", "Tokens" }
                                        th { scope: "col", class: "kit-mua__num kit-mua__col-cost", "Cost" }
                                        th { scope: "col", class: "kit-mua__num kit-mua__col-success", "Success" }
                                        th { scope: "col", class: "kit-mua__col-last", "Last used" }
                                    }
                                }
                                tbody {
                                    if loading {
                                        for i in 0..4 {
                                            tr { key: "{i}", class: "kit-mua__ph-row", "aria-hidden": "true",
                                                td { span { class: "kit-mua__ph kit-mua__ph--row" } }
                                                td { span { class: "kit-mua__ph kit-mua__ph--row" } }
                                                td { span { class: "kit-mua__ph kit-mua__ph--row" } }
                                                td { class: "kit-mua__col-cost", span { class: "kit-mua__ph kit-mua__ph--row" } }
                                                td { class: "kit-mua__col-success", span { class: "kit-mua__ph kit-mua__ph--row" } }
                                                td { class: "kit-mua__col-last", span { class: "kit-mua__ph kit-mua__ph--row" } }
                                            }
                                        }
                                    }
                                    for row in rows.iter() {
                                        tr { key: "{row.id}", id: "{row.id}", role: "row", tabindex: "0",
                                            class: if row.selected { "kit-mua__row is-isolated" } else { "kit-mua__row" },
                                            "aria-selected": "{row.selected}", "aria-label": "{row.sentence}",
                                            onclick: {
                                                let i = row.index;
                                                move |_| isolated.set(if isolated() == Some(i) { None } else { Some(i) })
                                            },
                                            onkeydown: {
                                                let (i, prev, next) = (row.index, row.prev.clone(), row.next.clone());
                                                move |event: KeyboardEvent| match event.key() {
                                                    Key::Enter => {
                                                        event.prevent_default();
                                                        isolated.set(if isolated() == Some(i) { None } else { Some(i) });
                                                    }
                                                    Key::ArrowUp => {
                                                        event.prevent_default();
                                                        if let Some(id) = &prev {
                                                            focus_id(id);
                                                        }
                                                    }
                                                    Key::ArrowDown => {
                                                        event.prevent_default();
                                                        if let Some(id) = &next {
                                                            focus_id(id);
                                                        }
                                                    }
                                                    _ => {}
                                                }
                                            },
                                            onmouseenter: {
                                                let i = row.index;
                                                move |_| hover_line.set(Some(i))
                                            },
                                            onmouseleave: move |_| hover_line.set(None),
                                            th { scope: "row", class: "kit-mua__model",
                                                span { class: "kit-mua__model-name", "{row.name}" }
                                                span { class: "kit-mua__maker",
                                                    if let Some(logo) = row.logo.clone() {
                                                        span { class: "kit-mua__logo", "aria-hidden": "true", {logo} }
                                                    }
                                                    "{row.maker}"
                                                }
                                            }
                                            td { class: "kit-mua__num", "{row.runs}"
                                                if let Some(d) = row.runs_delta.clone() {
                                                    DeltaBadge { delta: d }
                                                }
                                            }
                                            td { class: "kit-mua__num", "{row.tokens}"
                                                if let Some(d) = row.tokens_delta.clone() {
                                                    DeltaBadge { delta: d }
                                                }
                                            }
                                            td { class: "kit-mua__num kit-mua__col-cost", "{row.cost}" }
                                            td { class: "kit-mua__num kit-mua__col-success", "{row.success}" }
                                            td { class: "kit-mua__col-last", "{row.last}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            p { class: "kit-sr", role: "status", "aria-live": "polite", "{announce}" }
        }
    }
}
