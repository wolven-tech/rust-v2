use super::*;

pub(super) fn icon_card(ui: Ui, v: View, top: Rc<Vec<FinderEntry>>) -> Element {
    let id_press = v.id.clone();
    let id_ctx = v.id.clone();
    let id_open = v.id.clone();
    let id_more = v.id.clone();
    let id_mount = v.id.clone();
    let top_press = top.clone();
    let top_ctx = top.clone();
    let top_open = top.clone();
    let (ox, oy, file) = (v.x, v.y, v.file);
    let kind = if file { "file" } else { "folder" };
    let status = v.tag.unwrap_or("");
    let style = format!("left: {ox}px; top: {oy}px;");
    let name = v.name.clone();
    rsx! {
        div {
            id: "{v.dom}",
            class: "kit-afb__item",
            role: "option",
            "aria-selected": if v.selected { "true" } else { "false" },
            "aria-label": "{v.label}",
            tabindex: if v.focused { "0" } else { "-1" },
            "data-kind": kind,
            "data-status": status,
            style: "{style}",
            onmounted: move |event: MountedEvent| ui.remember(id_mount.clone(), event),
            onpointerdown: move |event: PointerEvent| {
                let p = event.client_coordinates();
                let touch = event.data().pointer_type() == "touch";
                ui.press(&top_press, &id_press, (p.x, p.y), (ox, oy), true, touch);
            },
            ondoubleclick: move |_| ui.open_item(&top_open, &id_open),
            oncontextmenu: move |event: MouseEvent| {
                event.prevent_default();
                event.stop_propagation();
                let p = event.client_coordinates();
                ui.select(&top_ctx, Some(Pick { id: id_ctx.clone(), file }));
                ui.open_menu(&id_ctx, p.x, p.y);
            },
            span { class: "kit-afb__glyph", "data-kind": kind, "aria-hidden": "true",
                if let Some(src) = v.logo.clone() {
                    img { class: "kit-afb__logo", src: src, alt: "" }
                }
            }
            if let Some(word) = v.tag {
                span { class: "kit-afb__tag", "data-status": word, "aria-hidden": "true",
                    span { class: "kit-afb__dot" }
                    {word}
                }
            }
            {bar_node(v.bar, &name)}
            span { class: "kit-afb__name", "aria-hidden": "true", {name.clone()} }
            button {
                class: "kit-afb__more",
                r#type: "button",
                tabindex: "-1",
                "aria-label": "Actions for {name}",
                onclick: move |event: MouseEvent| {
                    event.stop_propagation();
                    let p = event.client_coordinates();
                    ui.open_menu(&id_more, p.x, p.y);
                },
                "\u{22ef}"
            }
        }
    }
}

pub(super) fn list_row(ui: Ui, v: View, top: Rc<Vec<FinderEntry>>) -> Element {
    let id_press = v.id.clone();
    let id_open = v.id.clone();
    let id_toggle = v.id.clone();
    let id_ctx = v.id.clone();
    let id_mount = v.id.clone();
    let id_more = v.id.clone();
    let top_press = top.clone();
    let top_open = top.clone();
    let top_ctx = top.clone();
    let file = v.file;
    let kind = if file { "file" } else { "folder" };
    let indent = format!("--afb-depth: {};", v.depth);
    let level = (v.depth + 1).to_string();
    let disclose = if v.open { "Collapse " } else { "Expand " };
    let disclose_label = format!("{disclose}{}", v.name);
    rsx! {
        tr {
            id: "{v.dom}",
            class: "kit-afb__row",
            role: "row",
            tabindex: if v.focused { "0" } else { "-1" },
            "aria-level": "{level}",
            "aria-expanded": v.expandable.then_some(if v.open { "true" } else { "false" }),
            "aria-selected": if v.selected { "true" } else { "false" },
            "aria-label": "{v.label}",
            "data-kind": kind,
            onmounted: move |event: MountedEvent| ui.remember(id_mount.clone(), event),
            onpointerdown: move |event: PointerEvent| {
                let p = event.client_coordinates();
                let touch = event.data().pointer_type() == "touch";
                ui.press(&top_press, &id_press, (p.x, p.y), (0.0, 0.0), false, touch);
            },
            ondoubleclick: move |_| ui.open_item(&top_open, &id_open),
            oncontextmenu: move |event: MouseEvent| {
                event.prevent_default();
                let p = event.client_coordinates();
                ui.select(&top_ctx, Some(Pick { id: id_ctx.clone(), file }));
                ui.open_menu(&id_ctx, p.x, p.y);
            },
            td { role: "gridcell", style: "{indent}",
                if v.expandable {
                    button {
                        class: "kit-afb__disclose",
                        r#type: "button",
                        tabindex: "-1",
                        "aria-label": "{disclose_label}",
                        onclick: move |event: MouseEvent| {
                            event.stop_propagation();
                            ui.toggle_expand(&id_toggle);
                        },
                        if v.open { "\u{25be}" } else { "\u{25b8}" }
                    }
                }
                span { class: "kit-afb__glyph", "data-kind": kind, "aria-hidden": "true" }
                span { class: "kit-afb__name", {v.name.clone()} }
            }
            td { role: "gridcell",
                if let Some(word) = v.tag {
                    span { class: "kit-afb__tag", "data-status": word,
                        span { class: "kit-afb__dot" }
                        {v.status_text.clone()}
                    }
                } else {
                    span { {v.status_text.clone()} }
                }
            }
            td { role: "gridcell", class: "kit-afb__col--model", {v.model.clone()} }
            td { role: "gridcell", class: "kit-afb__col--tokens", {v.tokens.clone()} }
            td { role: "gridcell", class: "kit-afb__col--size", {v.size.clone()} }
            td { role: "gridcell",
                button {
                    class: "kit-afb__more",
                    r#type: "button",
                    tabindex: "-1",
                    "aria-label": "Actions for {v.name}",
                    onclick: move |event: MouseEvent| {
                        event.stop_propagation();
                        let p = event.client_coordinates();
                        ui.open_menu(&id_more, p.x, p.y);
                    },
                    "\u{22ef}"
                }
            }
        }
    }
}

pub(super) fn menu_item(
    ui: Ui,
    top: Rc<Vec<FinderEntry>>,
    menu_dom: String,
    menu_id: String,
    index: usize,
    action: FinderAction,
    active: usize,
) -> Element {
    let id = format!("{menu_dom}-{index}");
    let selected = if index == active { "true" } else { "false" };
    rsx! {
        div {
            id: "{id}",
            class: "kit-afb__menu-item",
            role: "menuitem",
            "data-active": selected,
            onclick: move |event: MouseEvent| {
                event.stop_propagation();
                ui.close_menu();
                ui.act(&top, action, &menu_id);
            },
            {action.label()}
        }
    }
}

pub(super) fn quick_look(ui: Ui, file: FinderFile, dom: String) -> Element {
    let title_id = format!("{dom}-title");
    let kind = file.kind.clone().unwrap_or_else(|| "Document".to_string());
    let meta = match file.size {
        Some(bytes) => format!("{kind} \u{b7} {}", format_size(bytes)),
        None => kind,
    };
    let tool = file.tool.clone().unwrap_or_else(|| "No tool".to_string());
    let duration = file.duration.map(format_seconds).unwrap_or_default();
    let outcome_word = outcome(&file);
    let request = file.request.clone().unwrap_or_default();
    let response = file.response.clone().unwrap_or_default();
    let name = file.name.clone();
    rsx! {
        div { class: "kit-afb__quick-scrim",
            div {
                id: "{dom}",
                class: "kit-afb__quick",
                role: "dialog",
                "aria-modal": "true",
                "aria-labelledby": "{title_id}",
                tabindex: "-1",
                onmounted: move |event: MountedEvent| {
                    let el = event.data();
                    spawn(async move {
                        let _ = el.set_focus(true).await;
                    });
                },
                onkeydown: move |event: KeyboardEvent| {
                    let key = event.key();
                    if key == Key::Escape || is_space(&key) {
                        event.stop_propagation();
                        event.prevent_default();
                        ui.close_quick();
                    }
                },
                header { class: "kit-afb__quick-head",
                    div {
                        h3 { id: "{title_id}", {name.clone()} }
                        p { class: "kit-afb__quick-meta", {meta.clone()} }
                    }
                    button {
                        class: "kit-afb__btn",
                        r#type: "button",
                        onclick: move |_| ui.close_quick(),
                        "Close"
                    }
                }
                div { class: "kit-afb__quick-body",
                    section { class: "kit-afb__block",
                        h4 { "Request" }
                        pre { class: "kit-afb__pre", tabindex: "0", role: "region", "aria-label": "Request", {request.clone()} }
                    }
                    section { class: "kit-afb__block",
                        h4 { "Response" }
                        pre { class: "kit-afb__pre", tabindex: "0", role: "region", "aria-label": "Response", {response.clone()} }
                    }
                }
                footer { class: "kit-afb__quick-foot",
                    span { {tool.clone()} }
                    span { {duration.clone()} }
                    span { class: "kit-afb__outcome", "data-failed": if file.failed { "true" } else { "false" }, {outcome_word} }
                }
            }
        }
    }
}

pub(super) fn details_pane(
    selected: Option<FinderEntry>,
    folder: Option<FinderAgent>,
    title: String,
    subtitle: String,
    total: usize,
) -> Element {
    let (name, kind, summary, info) = match (&selected, &folder) {
        (Some(entry), _) => (
            entry_name(entry).to_string(),
            match entry {
                FinderEntry::Agent(_) => "Folder".to_string(),
                FinderEntry::File(f) => f.kind.clone().unwrap_or_else(|| "Document".to_string()),
            },
            summary_text(entry),
            info_rows(entry),
        ),
        (None, Some(agent)) => {
            let entry = FinderEntry::Agent(agent.clone());
            (
                agent.name.clone(),
                "Folder".to_string(),
                summary_text(&entry),
                info_rows(&entry),
            )
        }
        (None, None) => (
            title,
            String::new(),
            subtitle,
            vec![("Items", total.to_string())],
        ),
    };
    let glyph = match &selected {
        Some(FinderEntry::File(_)) => "file",
        _ => "folder",
    };
    rsx! {
        div { class: "kit-afb__detail-head",
            span { class: "kit-afb__glyph kit-afb__glyph--lg", "data-kind": glyph, "aria-hidden": "true" }
            h3 { class: "kit-afb__detail-name", {name} }
            p { class: "kit-afb__detail-kind", {kind} }
        }
        p { class: "kit-afb__detail-summary", {summary} }
        dl { class: "kit-afb__info",
            for (label, value) in info {
                div { class: "kit-afb__info-row",
                    dt { {label} }
                    dd { {value} }
                }
            }
        }
    }
}

pub(super) fn bar_node(bar: Bar, name: &str) -> Element {
    match bar {
        Bar::Hidden => rsx! {},
        Bar::Shimmer => rsx! {
            div { class: "kit-afb__track", "data-indeterminate": "true", role: "progressbar",
                "aria-label": "{name}, in progress",
                span { class: "kit-afb__fill" }
            }
        },
        Bar::Value(pct) => rsx! {
            div { class: "kit-afb__track", role: "progressbar", "aria-label": "{name} progress",
                "aria-valuemin": "0", "aria-valuemax": "100", "aria-valuenow": "{pct}",
                span { class: "kit-afb__fill", style: "width: {pct}%;" }
            }
        },
    }
}

/// Keys on the content area: arrows, Home and End, Enter, Space, Backspace and the menu keys.
/// Unhandled keys pass to the window, where Escape moves up a folder.
pub(super) fn content_key(
    ui: Ui,
    top: &[FinderEntry],
    rows: &[Row],
    cols: usize,
    event: KeyboardEvent,
) {
    let key = event.key();
    let shift = event.modifiers().shift();
    let list = (ui.view)() == FinderView::List;
    let idx = current_index(rows, &(ui.focus)(), &(ui.selected)());
    let Some(row) = rows.get(idx) else {
        return;
    };
    let last = rows.len() - 1;
    let step = if list { 1 } else { cols.max(1) };
    let is_folder = matches!(row.entry, FinderEntry::Agent(_));
    let target = match key {
        Key::ArrowDown => Some((idx + step).min(last)),
        Key::ArrowUp => Some(idx.saturating_sub(step)),
        Key::ArrowRight if !list => Some((idx + 1).min(last)),
        Key::ArrowLeft if !list => Some(idx.saturating_sub(1)),
        Key::ArrowRight => {
            if is_folder && !row.open {
                ui.toggle_expand(&row.id);
                None
            } else if row.open
                && rows
                    .get(idx + 1)
                    .is_some_and(|r| r.parent.as_deref() == Some(row.id.as_str()))
            {
                Some(idx + 1)
            } else {
                None
            }
        }
        Key::ArrowLeft => {
            if row.open {
                ui.toggle_expand(&row.id);
                None
            } else {
                row.parent
                    .as_ref()
                    .and_then(|p| rows.iter().position(|r| &r.id == p))
            }
        }
        Key::Home => Some(0),
        Key::End => Some(last),
        _ => None,
    };
    if let Some(next) = target {
        event.prevent_default();
        ui.focus_row(&rows[next].id);
        return;
    }
    match key {
        Key::Enter => {
            event.prevent_default();
            ui.open_item(top, &row.id);
        }
        Key::Backspace => {
            event.prevent_default();
            ui.back(top);
        }
        Key::ContextMenu => {
            event.prevent_default();
            ui.open_menu_at_focus(&row.id);
        }
        Key::F10 if shift => {
            event.prevent_default();
            ui.open_menu_at_focus(&row.id);
        }
        _ if is_space(&key) => {
            event.prevent_default();
            if let FinderEntry::File(file) = &row.entry {
                ui.open_quick(top, file.clone());
            }
        }
        _ => {}
    }
}

/// Keys on the context menu: arrows move the active action, Enter or Space picks it, Escape
/// closes it and returns focus to the item, and Tab closes it.
pub(super) fn menu_key(
    mut ui: Ui,
    top: &[FinderEntry],
    actions: &[FinderAction],
    event: KeyboardEvent,
) {
    let Some(mut menu) = (ui.menu)() else {
        return;
    };
    let key = event.key();
    let n = actions.len().max(1);
    event.stop_propagation();
    if key == Key::Escape || key == Key::Tab {
        ui.close_menu();
        if key == Key::Escape {
            focus_after_frame(&ui.dom(&menu.id));
        }
        return;
    }
    if key == Key::ArrowDown {
        menu.active = (menu.active + 1) % n;
    } else if key == Key::ArrowUp {
        menu.active = (menu.active + n - 1) % n;
    } else if key == Key::Enter || is_space(&key) {
        event.prevent_default();
        let picked = actions.get(menu.active).copied();
        ui.close_menu();
        if let Some(action) = picked {
            ui.act(top, action, &menu.id);
        }
        return;
    } else {
        return;
    }
    event.prevent_default();
    ui.menu.set(Some(menu));
}
