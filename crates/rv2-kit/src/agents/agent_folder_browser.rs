//! Agent folder browser: a multi-agent run browsed the way a file manager browses folders.
//!
//! Each agent is a folder, its subagents sit inside it as folders, and every document or
//! tool call is a file. Opening a file shows its request and response in Quick Look.
//!
//! Design choice: the content area is one tab stop. Arrow keys move a single focus point
//! through it: a listbox in icon view, a tree grid in list view.
//! Design choice: Quick Look and the context menu are local, not rv2-affect's Dialog and
//! ContextMenu. Dialog's Escape would also reach the window's Escape handler, which moves
//! up a folder. ContextMenu takes one item list for its whole wrapper, and each item here
//! offers its own actions.
//! Design choice: the context menu is `position: fixed`, so no ancestor of the window may
//! set `transform`, `filter` or `contain`.
//! Design choice: the component owns navigation, selection, search and icon positions. The
//! host owns the data and hears about every change through the callbacks.
//! Design choice: icon positions are in the content area's own space. The default grid is
//! sized from the measured width, so a phone shows three items per row.
//! Not implemented: modifier-key multi-select; Tab is not trapped inside Quick Look (focus
//! moves in on open and back to the file on close); touch drag of icons (a touch hold
//! opens the menu only).
//! Browser checks: double-click into a folder and back with Backspace; Space and Esc on
//! Quick Look; drag an icon and confirm onArrange; right-click and Shift+F10 menus; list
//! view expand and collapse with the arrow keys; phone width shows three icons per row;
//! search and clear; reduced motion turns the shimmer and transitions off.

use std::rc::Rc;

use dioxus::prelude::*;

use crate::agents::single_run_status_card::format_usd;
use crate::internal::{
    KIT_CSS, class_list, focus_after_frame, focus_id, next_id, sleep, use_element_width,
};

mod helpers;
mod parts;
mod state;

use helpers::*;
use parts::*;
use state::*;

pub use helpers::{format_count, format_seconds, format_size};

const CSS: Asset = asset!("/assets/agent-folder-browser.css");

/// Icon grid cell and the padding around the grid, in CSS px.
const CELL_W: f64 = 100.0;
const CELL_H: f64 = 108.0;
const PAD: f64 = 16.0;
/// A touch held this long opens the context menu; drift beyond `SLOP` px cancels it.
const HOLD_MS: u32 = 500;
const SLOP: f64 = 10.0;

/// Layout of the content area.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FinderView {
    #[default]
    Icons,
    List,
}

/// Status of a folder. `Idle` shows no tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FinderStatus {
    Running,
    Waiting,
    Failed,
    Done,
    Idle,
}

impl FinderStatus {
    /// The word in the tag, the details pane and the accessible name.
    pub fn word(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Waiting => "waiting",
            Self::Failed => "failed",
            Self::Done => "done",
            Self::Idle => "idle",
        }
    }
}

/// A tool call or a produced document.
#[derive(Clone, Debug, PartialEq)]
pub struct FinderFile {
    pub id: String,
    pub name: String,
    /// The spec's `type`, for example "PDF document".
    pub kind: Option<String>,
    /// Image URL shown in place of the document glyph.
    pub logo: Option<String>,
    pub tool: Option<String>,
    pub detail: Option<String>,
    /// Size in bytes.
    pub size: Option<u64>,
    /// Duration in seconds.
    pub duration: Option<f64>,
    pub updated: Option<String>,
    pub failed: bool,
    pub request: Option<String>,
    pub response: Option<String>,
}

impl FinderFile {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind: None,
            logo: None,
            tool: None,
            detail: None,
            size: None,
            duration: None,
            updated: None,
            failed: false,
            request: None,
            response: None,
        }
    }
}

/// A folder in the run. Its subagents and documents are its children.
#[derive(Clone, Debug, PartialEq)]
pub struct FinderAgent {
    pub id: String,
    pub name: String,
    pub status: Option<FinderStatus>,
    /// Fraction 0 to 1 of a running agent. Absent, the bar shimmers.
    pub progress: Option<f64>,
    pub model: Option<String>,
    pub logo: Option<String>,
    pub task: Option<String>,
    pub tokens: Option<u64>,
    pub cost: Option<f64>,
    pub updated: Option<String>,
    pub children: Vec<FinderEntry>,
}

impl FinderAgent {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            status: None,
            progress: None,
            model: None,
            logo: None,
            task: None,
            tokens: None,
            cost: None,
            updated: None,
            children: Vec::new(),
        }
    }
}

/// One child of a folder.
#[derive(Clone, Debug, PartialEq)]
pub enum FinderEntry {
    Agent(FinderAgent),
    File(FinderFile),
}

/// A context-menu pick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FinderAction {
    Open,
    Info,
    QuickLook,
    Pause,
    Start,
    Restart,
    Duplicate,
}

impl FinderAction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Info => "info",
            Self::QuickLook => "quick-look",
            Self::Pause => "pause",
            Self::Start => "start",
            Self::Restart => "restart",
            Self::Duplicate => "duplicate",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Info => "Get info",
            Self::QuickLook => "Quick Look",
            Self::Pause => "Pause",
            Self::Start => "Start",
            Self::Restart => "Restart",
            Self::Duplicate => "Duplicate",
        }
    }
}

/// An icon's position in the content area's own space, in CSS px.
#[derive(Clone, Debug, PartialEq)]
pub struct ItemPosition {
    pub id: String,
    pub x: f64,
    pub y: f64,
}

/// The selected child of the current folder.
#[component]
pub fn AgentFolderBrowser(
    agents: Vec<FinderAgent>,
    #[props(default = "Run".to_string(), into)] title: String,
    #[props(default, into)] subtitle: String,
    #[props(default)] default_view: FinderView,
    #[props(default)] on_open: Option<EventHandler<FinderAgent>>,
    #[props(default)] on_open_file: Option<EventHandler<(FinderFile, FinderAgent)>>,
    #[props(default)] on_select: Option<EventHandler<(Option<FinderAgent>, Option<FinderFile>)>>,
    #[props(default)] on_action: Option<
        EventHandler<(FinderAction, FinderAgent, Option<FinderFile>)>,
    >,
    #[props(default)] on_arrange: Option<EventHandler<(Vec<ItemPosition>, Option<FinderAgent>)>>,
    #[props(default, into)] class_name: String,
) -> Element {
    let uid = use_hook(next_id);
    let root_dom = format!("kit-afb-{uid}");
    let content_dom = format!("{root_dom}-content");
    let search_dom = format!("{root_dom}-search");
    let menu_dom = format!("{root_dom}-menu");
    let quick_dom = format!("{root_dom}-quick");

    let first = agents.first().map(|a| Pick {
        id: a.id.clone(),
        file: false,
    });
    let path = use_signal(Vec::<String>::new);
    let back = use_signal(Vec::<Vec<String>>::new);
    let forward = use_signal(Vec::<Vec<String>>::new);
    let selected = use_signal(move || first);
    let quick = use_signal(|| None::<String>);
    let menu = use_signal(|| None::<Menu>);
    let focus = use_signal(|| None::<String>);
    let expanded = use_signal(Vec::<String>::new);
    let view = use_signal(move || default_view);
    let query = use_signal(String::new);
    let arranged = use_signal(Vec::<Placed>::new);
    let drag = use_signal(|| None::<Drag>);
    let mounted = use_signal(Vec::<(String, MountedEvent)>::new);
    let mut live = use_signal(String::new);

    let ui = Ui {
        uid,
        path,
        back,
        forward,
        selected,
        quick,
        menu,
        focus,
        expanded,
        view,
        query,
        arranged,
        drag,
        mounted,
        on_open,
        on_open_file,
        on_select,
        on_action,
        on_arrange,
    };

    let top: Rc<Vec<FinderEntry>> =
        Rc::new(agents.iter().cloned().map(FinderEntry::Agent).collect());
    let current = path();
    let all: Rc<Vec<FinderEntry>> = Rc::new(ordered(children_at(&top, &current)));
    let query_now = query();
    let view_now = view();
    let is_icons = view_now == FinderView::Icons;
    let shown: Vec<FinderEntry> = all
        .iter()
        .filter(|e| matches_query(entry_name(e), &query_now))
        .cloned()
        .collect();
    let expanded_now = if is_icons { Vec::new() } else { expanded() };
    let mut rows_raw = Vec::new();
    push_rows(&shown, 0, None, &expanded_now, &mut rows_raw);
    let rows: Rc<Vec<Row>> = Rc::new(rows_raw);
    let cols = columns(use_element_width(content_dom.clone()), all.len());

    let snapshot: Vec<(String, String, String)> = all
        .iter()
        .filter(|e| matches!(e, FinderEntry::Agent(_)))
        .map(|e| {
            let word = shown_status(tag_of(e)).map_or("", FinderStatus::word);
            (
                entry_id(e).to_string(),
                entry_name(e).to_string(),
                word.to_string(),
            )
        })
        .collect();
    let mut seen = use_signal(|| snapshot.clone());
    use_effect(use_reactive((&snapshot,), move |(snapshot,)| {
        let previous = seen();
        let mut said = String::new();
        for (id, name, word) in &snapshot {
            let was = previous
                .iter()
                .find(|(p, _, _)| p == id)
                .map(|(_, _, w)| w.as_str());
            if was.is_some_and(|w| w != word.as_str()) && !word.is_empty() {
                said = format!("{name}, {word}");
            }
        }
        if !said.is_empty() {
            live.set(said);
        }
        seen.set(snapshot);
    }));

    let folder = folder_at(&top, &current);
    let folder_name = folder
        .as_ref()
        .map_or_else(|| title.clone(), |a| a.name.clone());
    let folder_sub = match &folder {
        Some(a) => a
            .task
            .clone()
            .or_else(|| a.updated.clone())
            .unwrap_or_default(),
        None => subtitle.clone(),
    };
    let mut crumbs: Vec<(Vec<String>, String)> = vec![(Vec::new(), title.clone())];
    for depth in 0..current.len() {
        let at = current[..=depth].to_vec();
        let name = folder_at(&top, &at).map(|a| a.name).unwrap_or_default();
        crumbs.push((at, name));
    }
    let current_crumb = current.len();
    let current_key = current.join("/");

    let arranged_now = arranged();
    let selected_now = selected();
    let focus_idx = current_index(&rows, &focus(), &selected_now);
    let focused_id = rows.get(focus_idx).map(|r| r.id.clone());
    let selected_id = selected_now.as_ref().map(|p| p.id.clone());
    let views: Vec<View> = rows
        .iter()
        .map(|row| {
            let index = all.iter().position(|e| entry_id(e) == row.id).unwrap_or(0);
            let (x, y) = place(&arranged_now, &current, &row.id, index, cols);
            view_of(
                row,
                (x, y),
                selected_id.as_deref(),
                focused_id.as_deref(),
                &root_dom,
            )
        })
        .collect();
    let canvas_h = views.iter().map(|v| v.y).fold(0.0_f64, f64::max) + CELL_H + PAD;

    let selected_entry = selected_now
        .as_ref()
        .and_then(|p| find_entry(&top, &current, &p.id));
    let quick_file = quick()
        .and_then(|id| find_entry(&top, &current, &id))
        .and_then(|e| match e {
            FinderEntry::File(f) => Some(f),
            FinderEntry::Agent(_) => None,
        });
    let menu_now = menu();
    let menu_actions_now = menu_now
        .as_ref()
        .and_then(|m| find_entry(&top, &current, &m.id))
        .as_ref()
        .map(menu_actions)
        .unwrap_or_default();
    let back_empty = back().is_empty();
    let forward_empty = forward().is_empty();
    let total = all.len();
    let root_class = class_list(
        if is_icons {
            "kit-afb"
        } else {
            "kit-afb kit-afb--list"
        },
        &class_name,
    );
    let empty_text = if total == 0 {
        "This folder is empty.".to_string()
    } else if shown.is_empty() {
        format!("No matches for \u{201c}{query_now}\u{201d}.")
    } else {
        String::new()
    };
    let count_text = if total == 1 {
        "1 item".to_string()
    } else {
        format!("{total} items")
    };

    let top_key = top.clone();
    let all_key = all.clone();
    let rows_key = rows.clone();
    let menu_id = menu_now.as_ref().map(|m| m.id.clone()).unwrap_or_default();
    let active = menu_now.as_ref().map_or(0, |m| m.active);

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        div {
            id: "{root_dom}",
            class: "{root_class}",
            role: "group",
            "aria-label": "{folder_name} folder browser",
            onpointerdown: move |_| {
                if (ui.menu)().is_some() {
                    ui.close_menu();
                }
            },
            onkeydown: {
                let top = top_key.clone();
                let search = search_dom.clone();
                move |event: KeyboardEvent| {
                    let key = event.key();
                    let mods = event.modifiers();
                    if (mods.ctrl() || mods.meta())
                        && matches!(&key, Key::Character(c) if c.as_str().eq_ignore_ascii_case("f"))
                    {
                        event.prevent_default();
                        focus_id(&search);
                    } else if key == Key::Escape {
                        ui.up(&top);
                    }
                }
            },
            header { class: "kit-afb__bar",
                div { class: "kit-afb__nav",
                    button {
                        class: "kit-afb__icon-btn",
                        r#type: "button",
                        "aria-label": "Back",
                        disabled: back_empty,
                        onclick: {
                            let top = top_key.clone();
                            move |_| ui.back(&top)
                        },
                        "\u{2039}"
                    }
                    button {
                        class: "kit-afb__icon-btn",
                        r#type: "button",
                        "aria-label": "Forward",
                        disabled: forward_empty,
                        onclick: {
                            let top = top_key.clone();
                            move |_| ui.forward(&top)
                        },
                        "\u{203a}"
                    }
                }
                div { class: "kit-afb__title",
                    h2 { class: "kit-afb__name", {folder_name.clone()} }
                    if !folder_sub.is_empty() {
                        p { class: "kit-afb__sub", {folder_sub.clone()} }
                    }
                }
                div { class: "kit-afb__views", role: "group", "aria-label": "View",
                    button {
                        class: "kit-afb__seg",
                        r#type: "button",
                        "aria-pressed": if is_icons { "true" } else { "false" },
                        onclick: move |_| ui.set_view(FinderView::Icons),
                        "Icons"
                    }
                    button {
                        class: "kit-afb__seg",
                        r#type: "button",
                        "aria-pressed": if is_icons { "false" } else { "true" },
                        onclick: move |_| ui.set_view(FinderView::List),
                        "List"
                    }
                }
                input {
                    id: "{search_dom}",
                    class: "kit-afb__search",
                    r#type: "search",
                    "aria-label": "Search {folder_name}",
                    placeholder: "Search",
                    value: "{query_now}",
                    oninput: move |event| ui.set_query(event.value()),
                }
            }
            div { class: "kit-afb__body",
                section { class: "kit-afb__main",
                    div {
                        id: "{content_dom}",
                        class: "kit-afb__content",
                        onkeydown: {
                            let top = top_key.clone();
                            let rows = rows_key.clone();
                            move |event: KeyboardEvent| content_key(ui, &top, &rows, cols, event)
                        },
                        onpointermove: move |event: PointerEvent| {
                            let p = event.client_coordinates();
                            ui.drag_move((p.x, p.y));
                        },
                        onpointerup: {
                            let top = top_key.clone();
                            let all = all_key.clone();
                            move |_| ui.drag_end(&top, &all, cols)
                        },
                        onpointerleave: {
                            let top = top_key.clone();
                            let all = all_key.clone();
                            move |_| ui.drag_end(&top, &all, cols)
                        },
                        if rows.is_empty() {
                            p { class: "kit-afb__empty", {empty_text.clone()} }
                        } else if is_icons {
                            div {
                                key: "{current_key}",
                                class: "kit-afb__icons",
                                role: "listbox",
                                "aria-label": "{folder_name} contents",
                                style: "height: {canvas_h}px;",
                                for v in views {
                                    {icon_card(ui, v, top_key.clone())}
                                }
                            }
                        } else {
                            table {
                                key: "{current_key}",
                                class: "kit-afb__table",
                                role: "treegrid",
                                "aria-label": "{folder_name} contents",
                                thead {
                                    tr { role: "row",
                                        th { role: "columnheader", "Name" }
                                        th { role: "columnheader", "Status" }
                                        th { role: "columnheader", class: "kit-afb__col--model", "Model" }
                                        th { role: "columnheader", class: "kit-afb__col--tokens", "Tokens" }
                                        th { role: "columnheader", class: "kit-afb__col--size", "Size" }
                                        th { role: "columnheader", span { class: "kit-sr", "Actions" } }
                                    }
                                }
                                tbody {
                                    for v in views {
                                        {list_row(ui, v, top_key.clone())}
                                    }
                                }
                            }
                        }
                    }
                }
                aside { class: "kit-afb__details", "aria-label": "Details",
                    {details_pane(selected_entry.clone(), folder.clone(), title.clone(), subtitle.clone(), total)}
                }
            }
            nav { class: "kit-afb__path", "aria-label": "Folder path",
                ol { class: "kit-afb__crumbs",
                    for (i, (at, name)) in crumbs.into_iter().enumerate() {
                        li { key: "{i}", class: "kit-afb__crumb",
                            if i == current_crumb {
                                span { "aria-current": "location", {name.clone()} }
                            } else {
                                button {
                                    r#type: "button",
                                    class: "kit-afb__crumb-btn",
                                    onclick: {
                                        let top = top_key.clone();
                                        move |_| ui.go(&top, at.clone())
                                    },
                                    {name.clone()}
                                }
                                span { class: "kit-afb__sep", "aria-hidden": "true", "\u{203a}" }
                            }
                        }
                    }
                }
                span { class: "kit-afb__count", {count_text.clone()} }
            }
            span { class: "kit-sr", role: "status", "aria-live": "polite", {live()} }
            if let Some(m) = menu_now.as_ref() {
                div {
                    id: "{menu_dom}",
                    class: "kit-afb__menu",
                    role: "menu",
                    tabindex: "-1",
                    "aria-label": "Actions",
                    "aria-activedescendant": "{menu_dom}-{active}",
                    style: "left: {m.x}px; top: {m.y}px;",
                    onmounted: move |event: MountedEvent| {
                        let el = event.data();
                        spawn(async move {
                            let _ = el.set_focus(true).await;
                        });
                    },
                    onkeydown: {
                        let top = top_key.clone();
                        let actions = menu_actions_now.clone();
                        move |event: KeyboardEvent| menu_key(ui, &top, &actions, event)
                    },
                    onpointerdown: move |event: PointerEvent| event.stop_propagation(),
                    for (i, action) in menu_actions_now.iter().copied().enumerate() {
                        {menu_item(ui, top_key.clone(), menu_dom.clone(), menu_id.clone(), i, action, active)}
                    }
                }
            }
            if let Some(file) = quick_file {
                {quick_look(ui, file, quick_dom.clone())}
            }
        }
    }
}
