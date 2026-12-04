//! Regional visibility map: a world map shaded by one brand measure, beside a ranked list of the same countries.
//!
//! Design choice: the map is one image named after its measure, and every value it shades is also a row in the
//! list, so the list is the accessible route to the figures.
//! Design choice: the list is one tab stop. Arrow keys move the active row through `aria-activedescendant`, and the
//! row's country lights on the map as focus lands. Enter toggles the zoom to that country's part of the world; Space
//! toggles its selection.
//! Design choice: the tab bar uses manual activation. Arrow keys move focus only, so a route change happens on Enter
//! or a click and never on a key that is only navigating.
//! Design choice: shading is five steps of `--kit-series-1` mixed into the surface, so one ramp reads in both themes.
//! Design choice: the screen renders inside the shared workspace frame, which supplies the sidebar; `layout` picks
//! the inset or flat look.
//! Not implemented: the period and filter controls do not narrow the rows, since the spec's data has no input for
//! them. The map outlines are coarse shapes of fifteen countries, not full geometry. The card is pinned to the
//! map's top-left corner rather than following the pointer, and it does not keep its content while it fades out.
//! The list does not scroll the active row into view. Menus close on Escape or a pick, not on an outside click.
//! Browser checks: hover lights a country and its row together; Tab reaches the list once and Home and End jump to
//! its ends; Enter zooms to a continent and a second Enter returns to the whole world; the tab bar scrolls inside its
//! own container at 390 px with no page overflow; loading pulses, and reduced motion stops the pulse and fades.

use dioxus::prelude::*;
use rv2_affect::date_picker::Day;

use crate::internal::{KIT_CSS, class_list, focus_after_frame, focus_id, next_id};
use crate::screens::workspace_frame_inset::{FrameStyle, WorkspaceFrame};

mod geometry;
mod logic;

pub use logic::*;

use geometry::{OUTLINES, centroid, outline_path};

const CSS: Asset = asset!("/assets/regional-visibility-map.css");

/// Shading steps, lowest first. `data-tone` carries the index into `TONES`.
const TONE_STEPS: usize = 5;
const TONES: [&str; TONE_STEPS] = ["0", "1", "2", "3", "4"];

/// Tabs shown in the bar. The rest sit behind the More menu.
pub const INLINE_TABS: [InsightTab; 5] = [
    InsightTab::Overview,
    InsightTab::Mentions,
    InsightTab::Sentiment,
    InsightTab::Regions,
    InsightTab::Sources,
];
pub const OVERFLOW_TABS: [InsightTab; 2] = [InsightTab::Competitors, InsightTab::Prompts];

/// One of the seven brand-insight tabs. `Regions` is the tab this screen is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InsightTab {
    Overview,
    Mentions,
    Sentiment,
    #[default]
    Regions,
    Sources,
    Competitors,
    Prompts,
}

impl InsightTab {
    pub fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Mentions => "Mentions",
            Self::Sentiment => "Sentiment",
            Self::Regions => "Regions",
            Self::Sources => "Sources",
            Self::Competitors => "Competitors",
            Self::Prompts => "Prompts",
        }
    }
}

/// Movement of each measure against the period before, in percentage points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RegionChange {
    pub visibility: f64,
    pub share_of_voice: f64,
    pub sentiment: f64,
}

/// One country's figures. `region_id` is the ISO 3166 numeric code.
#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    pub region_id: String,
    pub name: String,
    pub flag: Option<String>,
    pub visibility: f64,
    pub share_of_voice: f64,
    pub sentiment: f64,
    pub change: RegionChange,
}

/// The measure the map shades and the list sorts by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Measure {
    #[default]
    Visibility,
    ShareOfVoice,
    Sentiment,
}

impl Measure {
    pub const ALL: [Measure; 3] = [
        Measure::Visibility,
        Measure::ShareOfVoice,
        Measure::Sentiment,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Visibility => "Visibility",
            Self::ShareOfVoice => "Share of voice",
            Self::Sentiment => "Sentiment",
        }
    }

    pub fn value(self, row: &Region) -> f64 {
        match self {
            Self::Visibility => row.visibility,
            Self::ShareOfVoice => row.share_of_voice,
            Self::Sentiment => row.sentiment,
        }
    }

    pub fn change(self, row: &Region) -> f64 {
        match self {
            Self::Visibility => row.change.visibility,
            Self::ShareOfVoice => row.change.share_of_voice,
            Self::Sentiment => row.change.sentiment,
        }
    }

    fn unit_words(self) -> &'static str {
        match self {
            Self::Sentiment => "points",
            _ => "percent",
        }
    }
}

/// The period selector's choices. The custom choice opens a date range.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Period {
    Days7,
    Days15,
    #[default]
    Days30,
    Custom,
}

impl Period {
    pub const ALL: [Period; 4] = [
        Period::Days7,
        Period::Days15,
        Period::Days30,
        Period::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Days7 => "7 days",
            Self::Days15 => "15 days",
            Self::Days30 => "30 days",
            Self::Custom => "Custom",
        }
    }
}

/// Where the map is zoomed. `World` is the whole map.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MapZoom {
    #[default]
    World,
    Americas,
    Europe,
    Asia,
}

impl MapZoom {
    pub const ALL: [MapZoom; 4] = [
        MapZoom::World,
        MapZoom::Americas,
        MapZoom::Europe,
        MapZoom::Asia,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::World => "Whole world",
            Self::Americas => "Americas",
            Self::Europe => "Europe",
            Self::Asia => "Asia",
        }
    }

    /// SVG viewBox in the 1000 x 500 drawing space of `project`.
    pub fn view_box(self) -> &'static str {
        match self {
            Self::World => "0 0 1000 500",
            Self::Americas => "10 30 430 400",
            Self::Europe => "440 30 210 150",
            Self::Asia => "580 40 360 260",
        }
    }
}

/// The part of the world a country belongs to. Countries outside the three presets return `World`.
pub fn zoom_for_region(region_id: &str) -> MapZoom {
    match region_id {
        "840" | "124" | "484" | "076" | "032" => MapZoom::Americas,
        "826" | "250" | "276" | "724" | "380" => MapZoom::Europe,
        "392" | "156" | "356" | "682" => MapZoom::Asia,
        _ => MapZoom::World,
    }
}

/// One filter menu: its heading and the options it offers.
pub struct FilterGroup {
    pub label: &'static str,
    pub options: &'static [&'static str],
}

const FILTER_GROUPS: [FilterGroup; 3] = [
    FilterGroup {
        label: "Tags",
        options: &["Brand", "Product", "Pricing"],
    },
    FilterGroup {
        label: "Topics",
        options: &["Launches", "Support", "Hiring", "Pricing"],
    },
    FilterGroup {
        label: "Platforms",
        options: &["Chat assistant", "Search assistant", "Voice assistant"],
    },
];
/// Which menu is open. One menu at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OpenMenu {
    More,
    Config,
    Filter(usize),
}

/// How a menu entry behaves: a choice in a radio group, a switch, or a plain action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    Radio,
    Checkbox,
    Item,
}

impl EntryKind {
    fn role(self) -> &'static str {
        match self {
            Self::Radio => "menuitemradio",
            Self::Checkbox => "menuitemcheckbox",
            Self::Item => "menuitem",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MenuEntry {
    pub label: String,
    pub kind: EntryKind,
    pub checked: bool,
}

fn select_tab(
    mut tab: Signal<InsightTab>,
    on_tab_change: Option<EventHandler<InsightTab>>,
    next: InsightTab,
) {
    tab.set(next);
    if let Some(handler) = on_tab_change {
        handler.call(next);
    }
}

fn toggle_menu(mut open: Signal<Option<OpenMenu>>, which: OpenMenu) {
    let next = if open() == Some(which) {
        None
    } else {
        Some(which)
    };
    open.set(next);
}

/// A menu of entries. Arrow, Home and End move focus among the items; Escape closes it and returns focus to the
/// trigger. The first item takes focus on mount.
#[component]
fn MenuPanel(
    menu_id: String,
    trigger_id: String,
    label: String,
    entries: Vec<MenuEntry>,
    on_pick: EventHandler<usize>,
    on_close: EventHandler<()>,
    #[props(default, into)] class: String,
) -> Element {
    let mut at = use_signal(|| 0usize);
    let count = entries.len();
    let first = format!("{menu_id}-item-0");
    use_effect(move || focus_after_frame(&first));
    let key_menu = menu_id.clone();
    let key_trigger = trigger_id.clone();
    let class = class_list("kit-rmap__menu", &class);
    rsx! {
        div {
            id: "{menu_id}",
            class,
            role: "menu",
            "aria-label": "{label}",
            onkeydown: move |event: KeyboardEvent| {
                if event.key() == Key::Escape {
                    event.prevent_default();
                    on_close.call(());
                    focus_after_frame(&key_trigger);
                    return;
                }
                let step = match event.key() {
                    Key::ArrowDown => ListStep::Next,
                    Key::ArrowUp => ListStep::Previous,
                    Key::Home => ListStep::First,
                    Key::End => ListStep::Last,
                    _ => return,
                };
                event.prevent_default();
                if let Some(i) = step_index(count, Some(at()), step) {
                    focus_id(&format!("{key_menu}-item-{i}"));
                }
            },
            for (i, entry) in entries.iter().enumerate() {
                {
                    let role = entry.kind.role();
                    let checked = (entry.kind != EntryKind::Item)
                        .then_some(if entry.checked { "true" } else { "false" });
                    let text = entry.label.clone();
                    rsx! {
                        button {
                            id: "{menu_id}-item-{i}",
                            r#type: "button",
                            class: "kit-rmap__menu-item",
                            role,
                            "aria-checked": checked,
                            onfocus: move |_| at.set(i),
                            onclick: move |_| on_pick.call(i),
                            {text}
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn RegionalVisibilityMap(
    #[props(default)] region_rows: Vec<Region>,
    #[props(default = "Regional visibility".to_string(), into)] heading: String,
    #[props(default)] answer_count: u32,
    #[props(default)] reading_date: Option<Day>,
    #[props(default)] default_tab: InsightTab,
    #[props(default = "Workspace".to_string(), into)] workspace_name: String,
    #[props(default)] on_tab_change: Option<EventHandler<InsightTab>>,
    #[props(default)] on_navigate: Option<EventHandler<String>>,
    #[props(default)] on_answers: Option<EventHandler<()>>,
    #[props(default)] is_loading: bool,
    #[props(default)] is_empty: bool,
    #[props(default)] root_hook: Option<String>,
    #[props(default)] layout: FrameStyle,
    #[props(default, into)] class: String,
) -> Element {
    let uid = use_hook(next_id);
    let tab = use_signal(|| default_tab);
    let mut measure = use_signal(Measure::default);
    let mut period = use_signal(Period::default);
    let mut custom_range = use_signal(|| (String::new(), String::new()));
    let mut selected = use_signal(|| None::<String>);
    let mut hovered = use_signal(|| None::<String>);
    let mut active = use_signal(|| None::<String>);
    let mut list_focused = use_signal(|| false);
    let mut zoom = use_signal(MapZoom::default);
    let mut shading = use_signal(|| true);
    let mut open_menu = use_signal(|| None::<OpenMenu>);
    let mut filter_picks = use_signal(|| {
        FILTER_GROUPS
            .iter()
            .map(|group| vec![false; group.options.len()])
            .collect::<Vec<Vec<bool>>>()
    });

    let is_sample = !is_loading && !is_empty;
    let m = measure();
    let rows: Vec<Region> = if is_sample {
        ranked(&region_rows, m)
    } else {
        Vec::new()
    };
    let row_ids: Vec<String> = rows.iter().map(|row| row.region_id.clone()).collect();
    let (low, high) = domain(m, &rows);
    let active_pos = position_of(&row_ids, active().as_deref());
    let card_id: Option<String> =
        hovered().or_else(|| if list_focused() { active() } else { None });
    let card = card_id
        .as_deref()
        .and_then(|id| rows.iter().find(|row| row.region_id == id))
        .cloned();
    let card_lines = card.as_ref().map(figure_lines).unwrap_or_default();
    let card_open = card.is_some().then_some("true");
    let state = if is_loading {
        "loading"
    } else if is_empty {
        "empty"
    } else {
        "sample"
    };
    let class = class_list("kit-rmap", &class);
    let hook = root_hook.unwrap_or_default();
    let shading_on = shading();
    let zoom_now = zoom();
    let view_box = zoom_now.view_box();
    let map_label = format!("{} by country, {}", m.label(), zoom_now.label());
    let high_text = if rows.is_empty() {
        "No data".to_string()
    } else {
        value_text(m, high)
    };
    let active_desc = active_pos
        .map(|i| format!("kit-rmap-{uid}-row-{i}"))
        .unwrap_or_default();
    let list_label = format!("Regions ranked by {}", m.label());
    let first_row = row_ids.first().cloned();
    let key_ids = row_ids.clone();
    let tab_now = tab();
    let more_open = open_menu() == Some(OpenMenu::More);
    let config_open = open_menu() == Some(OpenMenu::Config);
    let overflow_current = OVERFLOW_TABS.contains(&tab_now);
    let period_now = period();
    let (custom_from, custom_to) = custom_range();
    let picks_now = filter_picks();
    let more_id = format!("kit-rmap-{uid}-more");
    let config_id = format!("kit-rmap-{uid}-config");
    let answers_text = answer_count.to_string();
    let reading_note = reading_date.map(|day| format!("Period ends {}", day.iso()));
    let zoom_entries: Vec<MenuEntry> = MapZoom::ALL
        .iter()
        .map(|zoom_choice| MenuEntry {
            label: zoom_choice.label().to_string(),
            kind: EntryKind::Radio,
            checked: zoom_now == *zoom_choice,
        })
        .chain(std::iter::once(MenuEntry {
            label: "Value shading".to_string(),
            kind: EntryKind::Checkbox,
            checked: shading_on,
        }))
        .collect();
    let more_entries: Vec<MenuEntry> = OVERFLOW_TABS
        .iter()
        .map(|overflow| MenuEntry {
            label: overflow.label().to_string(),
            kind: EntryKind::Item,
            checked: false,
        })
        .collect();
    let more_trigger = more_id.clone();
    let config_trigger = config_id.clone();
    let body = rsx! {
        div {
            class,
            "data-state": state,
            "data-hook": hook,
            header { class: "kit-rmap__top",
                h1 { class: "kit-rmap__heading", "{heading}" }
                div { class: "kit-rmap__tabs-scroll",
                    div {
                        class: "kit-rmap__tabs",
                        role: "tablist",
                        "aria-label": "Brand insights",
                        for (i, insight) in INLINE_TABS.iter().copied().enumerate() {
                            {
                                let is_current = tab_now == insight;
                                let stop = if is_current { "0" } else { "-1" };
                                let current_attr = is_current.then_some("true");
                                let tab_id = format!("kit-rmap-{uid}-tab-{i}");
                                rsx! {
                                    button {
                                        id: "{tab_id}",
                                        r#type: "button",
                                        class: "kit-rmap__tab",
                                        role: "tab",
                                        "aria-selected": "{is_current}",
                                        tabindex: stop,
                                        "data-current": current_attr,
                                        onclick: move |_| select_tab(tab, on_tab_change, insight),
                                        onkeydown: move |event: KeyboardEvent| {
                                            if let Some(next) = radio_step(INLINE_TABS.len(), i, &event.key()) {
                                                event.prevent_default();
                                                focus_id(&format!("kit-rmap-{uid}-tab-{next}"));
                                            }
                                        },
                                        {insight.label()}
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "kit-rmap__more",
                    button {
                        id: "{more_id}",
                        r#type: "button",
                        class: "kit-rmap__trigger",
                        "aria-haspopup": "menu",
                        "aria-expanded": "{more_open}",
                        "data-current": overflow_current.then_some("true"),
                        onclick: move |_| toggle_menu(open_menu, OpenMenu::More),
                        "More"
                    }
                    if more_open {
                        MenuPanel {
                            menu_id: format!("kit-rmap-{uid}-more-menu"),
                            trigger_id: more_trigger.clone(),
                            label: "More brand insights".to_string(),
                            entries: more_entries,
                            on_pick: move |i: usize| {
                                if let Some(next) = OVERFLOW_TABS.get(i) {
                                    select_tab(tab, on_tab_change, *next);
                                }
                                open_menu.set(None);
                                focus_after_frame(&more_trigger);
                            },
                            on_close: move |_| open_menu.set(None),
                        }
                    }
                }
                button {
                    r#type: "button",
                    class: "kit-rmap__answers",
                    onclick: move |_| {
                        if let Some(handler) = on_answers {
                            handler.call(());
                        }
                    },
                    span { class: "kit-rmap__answers-count", "aria-live": "polite", "{answers_text}" }
                    " answers"
                }
            }
            div { class: "kit-rmap__controls",
                div { class: "kit-rmap__segmented", role: "radiogroup", "aria-label": "Period",
                    for (i, choice) in Period::ALL.iter().copied().enumerate() {
                        {
                            let is_current = period_now == choice;
                            let stop = if is_current { "0" } else { "-1" };
                            let checked = if is_current { "true" } else { "false" };
                            let seg_id = format!("kit-rmap-{uid}-period-{i}");
                            rsx! {
                                button {
                                    id: "{seg_id}",
                                    r#type: "button",
                                    class: "kit-rmap__seg",
                                    role: "radio",
                                    "aria-checked": "{checked}",
                                    tabindex: stop,
                                    onclick: move |_| period.set(choice),
                                    onkeydown: move |event: KeyboardEvent| {
                                        if let Some(next) = radio_step(Period::ALL.len(), i, &event.key()) {
                                            event.prevent_default();
                                            period.set(Period::ALL[next]);
                                            focus_id(&format!("kit-rmap-{uid}-period-{next}"));
                                        }
                                    },
                                    {choice.label()}
                                }
                            }
                        }
                    }
                }
                if period_now == Period::Custom {
                    fieldset { class: "kit-rmap__range",
                        legend { "Custom range" }
                        input {
                            r#type: "date",
                            class: "kit-rmap__date",
                            "aria-label": "From",
                            value: "{custom_from}",
                            onchange: move |event: FormEvent| {
                                custom_range.set((event.value(), custom_range().1));
                            },
                        }
                        input {
                            r#type: "date",
                            class: "kit-rmap__date",
                            "aria-label": "To",
                            value: "{custom_to}",
                            onchange: move |event: FormEvent| {
                                custom_range.set((custom_range().0, event.value()));
                            },
                        }
                    }
                }
                div { class: "kit-rmap__filters",
                    for (gi, group) in FILTER_GROUPS.iter().enumerate() {
                        {
                            let picks = picks_now[gi].clone();
                            let count = picks.iter().filter(|picked| **picked).count();
                            let is_open = open_menu() == Some(OpenMenu::Filter(gi));
                            let label = if count > 0 {
                                format!("{} ({count})", group.label)
                            } else {
                                group.label.to_string()
                            };
                            let trigger_id = format!("kit-rmap-{uid}-filter-{gi}");
                            let menu_id = format!("kit-rmap-{uid}-filter-menu-{gi}");
                            let entries: Vec<MenuEntry> = group
                                .options
                                .iter()
                                .zip(picks.iter())
                                .map(|(option, picked)| MenuEntry {
                                    label: option.to_string(),
                                    kind: EntryKind::Checkbox,
                                    checked: *picked,
                                })
                                .collect();
                            let menu_trigger = trigger_id.clone();
                            rsx! {
                                div { class: "kit-rmap__filter-wrap",
                                    button {
                                        id: "{trigger_id}",
                                        r#type: "button",
                                        class: "kit-rmap__trigger",
                                        "aria-haspopup": "menu",
                                        "aria-expanded": "{is_open}",
                                        onclick: move |_| toggle_menu(open_menu, OpenMenu::Filter(gi)),
                                        {label}
                                    }
                                    if is_open {
                                        MenuPanel {
                                            menu_id,
                                            trigger_id: menu_trigger,
                                            label: format!("{} filter", group.label),
                                            entries,
                                            on_pick: move |j: usize| {
                                                let mut next = filter_picks();
                                                if let Some(slot) = next.get_mut(gi).and_then(|v| v.get_mut(j)) {
                                                    *slot = !*slot;
                                                }
                                                filter_picks.set(next);
                                            },
                                            on_close: move |_| open_menu.set(None),
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            section {
                class: "kit-rmap__panel",
                "aria-busy": "{is_loading}",
                "aria-label": "Regions",
                div { class: "kit-rmap__config-wrap",
                    button {
                        id: "{config_id}",
                        r#type: "button",
                        class: "kit-rmap__trigger kit-rmap__config",
                        "aria-label": "Chart settings",
                        "aria-haspopup": "menu",
                        "aria-expanded": "{config_open}",
                        onclick: move |_| toggle_menu(open_menu, OpenMenu::Config),
                        "Chart"
                    }
                    if config_open {
                        MenuPanel {
                            menu_id: format!("kit-rmap-{uid}-config-menu"),
                            trigger_id: config_trigger.clone(),
                            label: "Chart settings".to_string(),
                            entries: zoom_entries,
                            class: "kit-rmap__menu--end",
                            on_pick: move |i: usize| {
                                if let Some(choice) = MapZoom::ALL.get(i) {
                                    zoom.set(*choice);
                                    open_menu.set(None);
                                    focus_after_frame(&config_trigger);
                                } else {
                                    shading.set(!shading());
                                }
                            },
                            on_close: move |_| open_menu.set(None),
                        }
                    }
                }
                div { class: "kit-rmap__stage",
                    div { class: "kit-rmap__frame", role: "img", "aria-label": "{map_label}",
                        svg {
                            class: "kit-rmap__svg",
                            "viewBox": "{view_box}",
                            "preserveAspectRatio": "xMidYMid meet",
                            "aria-hidden": "true",
                            for shape in OUTLINES.iter() {
                                {
                                    let id = shape.region_id;
                                    let row = rows.iter().find(|row| row.region_id == id);
                                    let present = row.is_some();
                                    let tone = match row {
                                        None => "none",
                                        Some(_) if !shading_on => "flat",
                                        Some(row) => TONES[tone_index(m.value(row), low, high)],
                                    };
                                    let d = outline_path(shape.lonlat);
                                    let (cx, cy) = centroid(shape.lonlat);
                                    let is_selected = selected().as_deref() == Some(id);
                                    let is_lit = card_id.as_deref() == Some(id);
                                    let is_dim = card_id.is_some() && !is_lit;
                                    let selected_attr = is_selected.then_some("true");
                                    let lit_attr = is_lit.then_some("true");
                                    let dim_attr = is_dim.then_some("true");
                                    let dot = (present && !shading_on).then_some("true");
                                    rsx! {
                                        path {
                                            class: "kit-rmap__country",
                                            d: "{d}",
                                            "data-region": id,
                                            "data-tone": tone,
                                            "data-selected": selected_attr,
                                            "data-lit": lit_attr,
                                            "data-dim": dim_attr,
                                            onclick: move |_| {
                                                if present {
                                                    selected.set(Some(id.to_string()));
                                                    active.set(Some(id.to_string()));
                                                }
                                            },
                                            onmouseenter: move |_| {
                                                if present {
                                                    hovered.set(Some(id.to_string()));
                                                }
                                            },
                                            onmouseleave: move |_| hovered.set(None),
                                        }
                                        if dot.is_some() {
                                            circle {
                                                class: "kit-rmap__dot",
                                                "cx": "{cx}",
                                                "cy": "{cy}",
                                                "r": "5",
                                                "aria-hidden": "true",
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "kit-rmap__card", "data-open": card_open, "aria-hidden": "true",
                            if let Some(region) = card.as_ref() {
                                div { class: "kit-rmap__card-head",
                                    span { class: "kit-rmap__flag", {region.flag.clone().unwrap_or_default()} }
                                    span { class: "kit-rmap__card-name", {region.name.clone()} }
                                }
                                for line in card_lines.iter() {
                                    div { class: "kit-rmap__card-row",
                                        span { {line.label} }
                                        span { class: "kit-rmap__card-value", {line.value.clone()} }
                                        span { class: "kit-rmap__change", "data-sign": line.sign, {line.change.clone()} }
                                    }
                                }
                                if let Some(note) = reading_note.as_ref() {
                                    p { class: "kit-rmap__card-foot", {note.clone()} }
                                }
                            }
                        }
                    }
                    div { class: "kit-rmap__legend", "aria-hidden": "true",
                        span { "Low" }
                        span { class: "kit-rmap__scale" }
                        span { {high_text} }
                    }
                }
                div { class: "kit-rmap__side",
                    div { class: "kit-rmap__measure", role: "radiogroup", "aria-label": "Measure",
                        for (i, choice) in Measure::ALL.iter().copied().enumerate() {
                            {
                                let is_current = m == choice;
                                let stop = if is_current { "0" } else { "-1" };
                                let checked = if is_current { "true" } else { "false" };
                                let seg_id = format!("kit-rmap-{uid}-measure-{i}");
                                rsx! {
                                    button {
                                        id: "{seg_id}",
                                        r#type: "button",
                                        class: "kit-rmap__seg",
                                        role: "radio",
                                        "aria-checked": "{checked}",
                                        tabindex: stop,
                                        onclick: move |_| measure.set(choice),
                                        onkeydown: move |event: KeyboardEvent| {
                                            if let Some(next) = radio_step(Measure::ALL.len(), i, &event.key()) {
                                                event.prevent_default();
                                                measure.set(Measure::ALL[next]);
                                                focus_id(&format!("kit-rmap-{uid}-measure-{next}"));
                                            }
                                        },
                                        {choice.label()}
                                    }
                                }
                            }
                        }
                    }
                    div { class: "kit-rmap__list-wrap",
                        if is_loading {
                            div { class: "kit-rmap__list kit-rmap__list--placeholder", "aria-hidden": "true",
                                for _ in 0..5 {
                                    div { class: "kit-rmap__skeleton-row" }
                                }
                            }
                            p { class: "kit-sr", "Loading regions" }
                        } else if rows.is_empty() {
                            p { class: "kit-rmap__note", "No answers exist for this period yet." }
                        } else {
                            div {
                                id: "kit-rmap-{uid}-list",
                                class: "kit-rmap__list",
                                role: "listbox",
                                tabindex: "0",
                                "aria-label": "{list_label}",
                                "aria-activedescendant": "{active_desc}",
                                onfocus: move |_| {
                                    list_focused.set(true);
                                    if active().is_none() {
                                        active.set(first_row.clone());
                                    }
                                },
                                onblur: move |_| list_focused.set(false),
                                onkeydown: move |event: KeyboardEvent| {
                                    let key = event.key();
                                    if key == Key::Enter {
                                        event.prevent_default();
                                        if zoom() != MapZoom::World {
                                            zoom.set(MapZoom::World);
                                        } else if let Some(id) = active() {
                                            zoom.set(zoom_for_region(&id));
                                        }
                                    } else if key == Key::Character(" ".into()) {
                                        event.prevent_default();
                                        if let Some(id) = active() {
                                            let next = if selected().as_deref() == Some(id.as_str()) {
                                                None
                                            } else {
                                                Some(id)
                                            };
                                            selected.set(next);
                                        }
                                    } else {
                                        let step = match key {
                                            Key::ArrowDown | Key::ArrowRight => Some(ListStep::Next),
                                            Key::ArrowUp | Key::ArrowLeft => Some(ListStep::Previous),
                                            Key::Home => Some(ListStep::First),
                                            Key::End => Some(ListStep::Last),
                                            _ => None,
                                        };
                                        if let Some(step) = step {
                                            event.prevent_default();
                                            let current = position_of(&key_ids, active().as_deref());
                                            if let Some(i) = step_index(key_ids.len(), current, step) {
                                                active.set(Some(key_ids[i].clone()));
                                            }
                                        }
                                    }
                                },
                                for (index, row) in rows.iter().enumerate() {
                                    {
                                        let click_id = row.region_id.clone();
                                        let enter_id = row.region_id.clone();
                                        let row_id = format!("kit-rmap-{uid}-row-{index}");
                                        let label = row_label(row, m);
                                        let is_selected = selected().as_deref() == Some(row.region_id.as_str());
                                        let is_active = active_pos == Some(index);
                                        let is_lit = card_id.as_deref() == Some(row.region_id.as_str());
                                        let movement = m.change(row);
                                        let sign = change_sign(movement);
                                        let flag = row.flag.clone().unwrap_or_default();
                                        let name = row.name.clone();
                                        let value = value_text(m, m.value(row));
                                        let change = change_text(movement);
                                        let rank = index + 1;
                                        let selected_attr = is_selected.then_some("true");
                                        let active_attr = is_active.then_some("true");
                                        let lit_attr = is_lit.then_some("true");
                                        rsx! {
                                            div {
                                                id: "{row_id}",
                                                class: "kit-rmap__row",
                                                role: "option",
                                                "aria-selected": "{is_selected}",
                                                "aria-label": "{label}",
                                                "data-selected": selected_attr,
                                                "data-active": active_attr,
                                                "data-lit": lit_attr,
                                                onclick: move |_| {
                                                    let next = if selected().as_deref() == Some(click_id.as_str()) {
                                                        None
                                                    } else {
                                                        Some(click_id.clone())
                                                    };
                                                    selected.set(next);
                                                    active.set(Some(click_id.clone()));
                                                },
                                                onmouseenter: move |_| hovered.set(Some(enter_id.clone())),
                                                onmouseleave: move |_| hovered.set(None),
                                                span { class: "kit-rmap__rank", "aria-hidden": "true", "{rank}" }
                                                span { class: "kit-rmap__flag", "aria-hidden": "true", {flag} }
                                                span { class: "kit-rmap__name", "aria-hidden": "true", {name} }
                                                span { class: "kit-rmap__value", "aria-hidden": "true", {value} }
                                                span { class: "kit-rmap__change", "aria-hidden": "true", "data-sign": sign, {change} }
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
    };
    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        WorkspaceFrame {
            content: body,
            frame_style: layout,
            top_bar: false,
            workspace_name,
            on_navigate,
        }
    }
}
