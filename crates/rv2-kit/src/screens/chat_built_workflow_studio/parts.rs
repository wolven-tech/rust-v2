//! The message, table, composer and pane-handle pieces of the workbench.

use dioxus::prelude::*;

use super::model::*;

/// An edge drawn in canvas units, ready for the SVG path and its label.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DrawnEdge {
    pub(crate) key: String,
    pub(crate) d: String,
    pub(crate) mid: (f64, f64),
    pub(crate) label: String,
    pub(crate) target: usize,
    pub(crate) skipped: bool,
    pub(crate) live: bool,
}

/// A pane's drag handle. Keyboard: arrows resize by a step, Home and End take the bounds; double-click restores.
pub(crate) fn edge_handle(
    pane: Pane,
    value: f64,
    class: &'static str,
    mut drag: Signal<Option<PaneDrag>>,
    mut sizes: Signal<[f64; 3]>,
) -> Element {
    let (min, max, default) = pane.bounds();
    let orientation = if pane.along_x() {
        "vertical"
    } else {
        "horizontal"
    };
    let min_text = format!("{min}");
    let max_text = format!("{max}");
    let now = format!("{value:.0}");
    rsx! {
        div {
            class: "kit-wbs__edge-handle {class}",
            role: "separator",
            tabindex: "0",
            "aria-orientation": orientation,
            "aria-label": pane.label(),
            "aria-valuemin": "{min_text}",
            "aria-valuemax": "{max_text}",
            "aria-valuenow": "{now}",
            onpointerdown: move |event: PointerEvent| {
                event.prevent_default();
                let point = event.client_coordinates();
                drag.set(Some(PaneDrag {
                    pane,
                    start: axis(point.x, point.y, pane.along_x()),
                    origin: value,
                }));
            },
            ondoubleclick: move |_| sizes.write()[pane.index()] = default,
            onkeydown: move |event: KeyboardEvent| {
                if let Some(next) = key_target(pane, &event.key(), value) {
                    event.prevent_default();
                    sizes.write()[pane.index()] = next;
                }
            },
        }
    }
}

/// The body of one chat message: plain text, a list, or a sheet card that opens the sheet dialog.
pub(crate) fn message_body(
    body: &MessageBody,
    streaming: bool,
    sheet: Signal<Option<String>>,
) -> Element {
    match body {
        MessageBody::Text(text) if streaming => rsx! {
            p { class: "kit-wbs__text", dir: "auto",
                for (index, word) in text.split_whitespace().enumerate() {
                    span { key: "{index}", class: "kit-wbs__word", style: "--kit-wbs-i:{index};", "{word} " }
                }
            }
        },
        MessageBody::Text(text) => rsx! { p { class: "kit-wbs__text", dir: "auto", "{text}" } },
        MessageBody::List(items) => rsx! {
            ol { class: "kit-wbs__list",
                for (index, item) in items.iter().enumerate() {
                    li { key: "{index}", dir: "auto", "{item}" }
                }
            }
        },
        MessageBody::SheetCard {
            sheet_name,
            caption,
        } => {
            let name = sheet_name.clone();
            let mut sheet = sheet;
            rsx! {
                button {
                    r#type: "button",
                    class: "kit-wbs__sheet-card",
                    onclick: move |_| sheet.set(Some(name.clone())),
                    span { class: "kit-wbs__sheet-name", dir: "auto", "{sheet_name}" }
                    span { class: "kit-wbs__note", "{caption}" }
                }
            }
        }
    }
}

/// A plain table: one header cell per column and one row per record.
pub(crate) fn table_node(table: &Table) -> Element {
    let columns = table.columns.clone();
    let rows = table.rows.clone();
    rsx! {
        table { class: "kit-wbs__table",
            thead {
                tr {
                    for column in columns.iter() {
                        th { scope: "col", dir: "auto", "{column}" }
                    }
                }
            }
            tbody {
                for (index, row) in rows.iter().enumerate() {
                    tr { key: "{index}",
                        for cell in row.iter() {
                            td { dir: "auto", "{cell}" }
                        }
                    }
                }
            }
        }
    }
}

/// The composer: Enter sends and Shift+Enter adds a line. Typing `/` opens the slash-command list, which
/// Esc dismisses. The attach, mode and voice controls sit beside the send control.
#[component]
pub(crate) fn StudioComposer(
    on_send: EventHandler<String>,
    on_command: EventHandler<SlashCommand>,
) -> Element {
    let mut draft = use_signal(String::new);
    let mut dismissed = use_signal(|| false);
    let matches = if dismissed() {
        Vec::new()
    } else {
        commands_for(&draft())
    };
    let first = matches.first().map(|(_, _, command)| *command);
    let has_matches = !matches.is_empty();
    let mut submit = move || {
        let text = draft();
        if !text.trim().is_empty() {
            on_send.call(text);
            draft.set(String::new());
        }
    };
    rsx! {
        div { class: "kit-wbs__composer",
            if has_matches {
                ul { class: "kit-wbs__commands", role: "listbox", "aria-label": "Slash commands",
                    for (name, help, command) in matches.clone() {
                        li { key: "{name}", role: "option", "aria-selected": "false",
                            button {
                                r#type: "button",
                                class: "kit-wbs__command",
                                onclick: move |_| {
                                    on_command.call(command);
                                    draft.set(String::new());
                                },
                                span { class: "kit-wbs__command-name", "{name}" }
                                span { class: "kit-wbs__note", "{help}" }
                            }
                        }
                    }
                }
            }
            div { class: "kit-wbs__input-row",
                button { r#type: "button", class: "kit-wbs__tool", "aria-label": "Attach a file", "+" }
                textarea {
                    class: "kit-wbs__input",
                    "aria-label": "Message the assistant",
                    rows: "1",
                    placeholder: "Describe an automation, or type /",
                    value: "{draft}",
                    oninput: move |event: FormEvent| {
                        draft.set(event.value());
                        dismissed.set(false);
                    },
                    onkeydown: move |event: KeyboardEvent| {
                        if event.key() == Key::Escape && has_matches {
                            event.prevent_default();
                            dismissed.set(true);
                        } else if event.key() == Key::Enter && !event.modifiers().shift() {
                            event.prevent_default();
                            match first {
                                Some(command) if has_matches => {
                                    on_command.call(command);
                                    draft.set(String::new());
                                }
                                _ => submit(),
                            }
                        }
                    },
                }
                select { class: "kit-wbs__mode", "aria-label": "Mode",
                    option { value: "auto", "Auto" }
                    option { value: "plan", "Plan" }
                }
                button { r#type: "button", class: "kit-wbs__tool", "aria-label": "Voice input", "Mic" }
                button {
                    r#type: "button",
                    class: "kit-wbs__send",
                    "aria-label": "Send",
                    onclick: move |_| submit(),
                    "Send"
                }
            }
        }
    }
}
