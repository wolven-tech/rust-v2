//! A workbench for an automation an assistant builds in a chat. The person describes the automation, the
//! assistant assembles it as a graph of steps beside the chat, each step is tested against sample rows, and
//! a test that would touch real data asks first.
//!
//! Design choice: the graph is laid out from `edges`. A step sits one column past the steps that feed it, and
//! an edge with a branch name drops its target into the row below.
//! Design choice: pane sizes, the sidebar fold, the logs fold, the selected step, the logs tab and the canvas
//! view are owned here. Everything else is host data.
//! Design choice: the steps are one Tab stop with roving focus. Arrow keys follow the drawn geometry, so a
//! branch below is reached by pressing Down.
//! Design choice: the slash commands are the three this screen performs itself: test, publish and fit.
//! Design choice: a question's buttons come from the host, and the button that names a run also starts it.
//! Design choice: below 560px of canvas the steps stack top to bottom and the canvas scrolls natively.
//! Design choice: each word of a reply still arriving is its own span, so the reveal is CSS and reduced
//! motion turns it off without a script.
//! Not implemented: attach and voice input. Their buttons render, but no host callback receives them.
//! Not implemented: the plan/auto selector is local state the host does not read yet.
//! Not implemented: gliding to every new card. Follow glides to the running step only.
//! Browser checks: Tab enters the steps once; Down reaches a branch below; a dashed branch reads "Skipped";
//! the sheet's Close takes focus on open and Esc returns focus to the opener; at 390px there is no sideways
//! page scroll.

mod model;
mod parts;

use std::rc::Rc;

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use rv2_affect::button::{Button, ButtonVariant};
use rv2_affect::dialog::Dialog;
use rv2_affect::skeleton::Skeleton;

use super::assistant_start_page::tab_after_move;
use crate::internal::{KIT_CSS, each_resize, focus_after_frame, focus_id, next_id};

pub use model::*;
use parts::*;

const CSS: Asset = asset!("/assets/chat-built-workflow-studio.css");

/// A chat with an assistant that builds a workflow beside it.
#[component]
pub fn ChatBuiltWorkflowStudio(
    /// The opening prompt, shown as the first message of the thread.
    #[props(default, into)]
    prompt: String,
    #[props(default)] chats: Vec<Chat>,
    #[props(default, into)] workspace: String,
    #[props(default = "Assistant".to_string(), into)] assistant_name: String,
    #[props(default, into)] initials: String,
    #[props(default)] workflow: Workflow,
    #[props(default)] runs: Vec<Run>,
    #[props(default)] logs: Vec<LogRow>,
    #[props(default)] sheets: Vec<Sheet>,
    #[props(default)] messages: Vec<ChatMessage>,
    #[props(default)] question: Option<Question>,
    #[props(default)] loading: bool,
    #[props(default)] empty: bool,
    /// The assistant is adding steps: steps drop in, edges draw after their target, and the reply reveals.
    #[props(default)]
    building: bool,
    #[props(default = format_duration_default)] format_duration: fn(u64) -> String,
    #[props(default)] on_prompt: Option<EventHandler<String>>,
    #[props(default)] on_run: Option<EventHandler<RunMode>>,
    /// Called with the question's block identifier and the chosen action identifier.
    #[props(default)]
    on_resolve: Option<EventHandler<(String, String)>>,
    #[props(default)] on_publish: Option<EventHandler<()>>,
    #[props(default)] on_navigate: Option<EventHandler<String>>,
) -> Element {
    let id = use_hook(|| format!("kit-wbs-{}", next_id()));
    let board_id = format!("{id}-board");
    let cells = layout_cells(&workflow.steps, &workflow.edges);
    let heads = group_heads(&workflow.steps, &cells);
    let origins: Vec<(f64, f64)> = cells.iter().map(|&cell| origin_of(cell)).collect();
    let centres: Vec<(f64, f64)> = origins
        .iter()
        .map(|&(x, y)| (x + CARD_W / 2.0, y + CARD_H / 2.0))
        .collect();
    let (world_w, world_h) = world_size(&cells);
    let keys: Vec<String> = workflow
        .steps
        .iter()
        .map(|step| step.step_key.clone())
        .collect();
    let drawn: Vec<DrawnEdge> = workflow
        .edges
        .iter()
        .enumerate()
        .filter_map(|(index, edge)| {
            let from = workflow
                .steps
                .iter()
                .position(|s| s.step_key == edge.from)?;
            let to = workflow.steps.iter().position(|s| s.step_key == edge.to)?;
            let (x1, y1) = (origins[from].0 + CARD_W, origins[from].1 + CARD_H / 2.0);
            let (x2, y2) = (origins[to].0, origins[to].1 + CARD_H / 2.0);
            let bend = ((x2 - x1) / 2.0).max(24.0);
            Some(DrawnEdge {
                key: format!("e{index}"),
                d: format!(
                    "M {x1} {y1} C {} {y1}, {} {y2}, {x2} {y2}",
                    x1 + bend,
                    x2 - bend
                ),
                mid: ((x1 + x2) / 2.0, (y1 + y2) / 2.0),
                label: edge.label.clone(),
                target: to,
                skipped: workflow.steps[to].state == StepState::Skipped,
                live: workflow.steps[to].state == StepState::Running,
            })
        })
        .collect();

    let mut sidebar_open = use_signal(|| false);
    let mut search = use_signal(String::new);
    let mut sizes = use_signal(|| {
        [
            Pane::Chat.bounds().2,
            Pane::List.bounds().2,
            Pane::Logs.bounds().2,
        ]
    });
    let mut pane_drag = use_signal(|| None::<PaneDrag>);
    let mut logs_open = use_signal(|| true);
    let mut log_side = use_signal(|| LogSide::Output);
    let mut selected = use_signal(|| None::<String>);
    let mut focus = use_signal(|| None::<String>);
    let mut view = use_signal(View::default);
    let mut following = use_signal(|| true);
    let mut fitted = use_signal(|| true);
    let mut world = use_signal(|| (0.0_f64, 0.0_f64));
    let mut narrow = use_signal(|| false);
    let mut board_mount = use_signal(|| None::<Rc<MountedData>>);
    let mut pan_drag = use_signal(|| None::<PanDrag>);
    let mut moved = use_signal(|| false);
    let mut phone_workflow = use_signal(|| false);
    let mut sheet = use_signal(|| None::<String>);
    let mut answered = use_signal(|| None::<String>);

    let focus_at = focus()
        .and_then(|key| keys.iter().position(|known| *known == key))
        .unwrap_or(0);
    let selected_at = selected()
        .and_then(|key| keys.iter().position(|known| *known == key))
        .or_else(|| default_selected(&workflow.steps));
    let running_centre = workflow
        .steps
        .iter()
        .position(|step| step.state == StepState::Running)
        .map(|index| centres[index]);
    let latest = latest_run(&runs).cloned();
    let answer_line = question
        .as_ref()
        .and_then(|q| q.answered.clone())
        .or_else(|| answered());
    let question_open = question.is_some() && answer_line.is_none();
    let (status_slug, status_word, status_note) = if question_open {
        (
            "needs-you",
            "Needs you",
            question.as_ref().map(|q| q.text.clone()),
        )
    } else {
        match workflow.status {
            WorkflowStatus::Draft => ("draft", "Draft", None),
            WorkflowStatus::NeedsYou => ("needs-you", "Needs you", None),
            WorkflowStatus::Published => ("published", "Published", None),
        }
    };
    let source_name = workflow
        .steps
        .iter()
        .find_map(|step| step.source.clone())
        .unwrap_or_default();
    let log_tag = match latest.as_ref().map(|run| run.mode) {
        Some(RunMode::Live) => format!("Live: {source_name}"),
        _ => "Sample data".to_string(),
    };
    let summary_line = latest
        .as_ref()
        .filter(|run| run.state != RunState::Running)
        .map(|run| run_summary(run, &workflow.steps));
    let log_head_flags = log_heads(&logs);
    let shown_chats: Vec<Chat> = filter_chats(&chats, &search())
        .into_iter()
        .cloned()
        .collect();
    let sheet_now = sheet().and_then(|name| sheets.iter().find(|s| s.name == name).cloned());
    let sheet_title = sheet_now
        .as_ref()
        .map(|s| s.name.clone())
        .unwrap_or_default();
    let sheet_at = sheet_now
        .as_ref()
        .map(|s| s.at_label.clone())
        .unwrap_or_default();
    let sidebar_w = if sidebar_open() {
        SIDEBAR_OPEN
    } else {
        SIDEBAR_FOLDED
    };
    let chat_px = sizes()[Pane::Chat.index()];
    let list_px = sizes()[Pane::List.index()];
    let logs_px = sizes()[Pane::Logs.index()];
    let logs_style = if logs_open() {
        format!("height:{logs_px}px;")
    } else {
        String::new()
    };
    let logs_body_style = format!("--kit-wbs-list-px: {list_px}px;");
    let view_now = view();
    let is_narrow = narrow();
    let phone_mode = if phone_workflow() { "workflow" } else { "chat" };
    let board_centres = centres.clone();
    let board_keys = keys.clone();
    let board_key_id = board_id.clone();
    let question_block = question.clone();

    // Relayout and refit when the graph changes.
    use_effect(use_reactive(
        (&workflow.steps, &workflow.edges),
        move |(steps, edges)| {
            let size = world_size(&layout_cells(&steps, &edges));
            world.set(size);
            if fitted() {
                with_board(board_mount, move |board| view.set(fit_view(size, board)));
            }
        },
    ));

    // Follow glides to the running step only while following is on.
    use_effect(use_reactive((&running_centre,), move |(centre,)| {
        let Some(point) = centre else {
            return;
        };
        if *following.peek() {
            with_board(board_mount, move |board| {
                let zoom = view.peek().zoom;
                let (pan_x, pan_y) = centred_pan(point, zoom, board);
                view.set(View { pan_x, pan_y, zoom });
            });
        }
    }));

    let mut pick = move |key: String, side: Option<LogSide>| {
        selected.set(Some(key));
        if let Some(side) = side {
            log_side.set(side);
        }
        logs_open.set(true);
    };

    let mut zoom_to = move |zoom: f64| {
        following.set(false);
        fitted.set(false);
        let current = *view.peek();
        view.set(View { zoom, ..current });
    };

    let mut fit_now = move || {
        fitted.set(true);
        following.set(false);
        let size = *world.peek();
        with_board(board_mount, move |board| view.set(fit_view(size, board)));
    };

    let mut run_command = move |command: SlashCommand| match command {
        SlashCommand::Test => {
            if let Some(run) = on_run {
                run.call(RunMode::Sample);
            }
        }
        SlashCommand::Publish => {
            if let Some(publish) = on_publish {
                publish.call(());
            }
        }
        SlashCommand::Fit => fit_now(),
    };

    let mut move_focus = {
        let keys = keys.clone();
        let origins = origins.clone();
        let id = id.clone();
        move |index: usize| {
            focus.set(Some(keys[index].clone()));
            focus_after_frame(&format!("{id}-step-{index}"));
            let origin = origins[index];
            with_board(board_mount, move |board| {
                let current = *view.peek();
                if !card_visible(current, origin, board) {
                    let centre = (origin.0 + CARD_W / 2.0, origin.1 + CARD_H / 2.0);
                    let (pan_x, pan_y) = centred_pan(centre, current.zoom, board);
                    view.set(View {
                        pan_x,
                        pan_y,
                        ..current
                    });
                }
            });
        }
    };

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        div {
            class: "kit-wbs",
            "data-sidebar": if sidebar_open() { "open" } else { "folded" },
            "data-phone": phone_mode,
            style: "--kit-wbs-side: {sidebar_w}px; --kit-wbs-chat-px: {chat_px}px;",
            onpointermove: move |event: PointerEvent| {
                if let Some(drag) = pane_drag() {
                    let point = event.client_coordinates();
                    let (min, max, _) = drag.pane.bounds();
                    let delta = axis(point.x, point.y, drag.pane.along_x()) - drag.start;
                    sizes.write()[drag.pane.index()] =
                        resize_value(drag.origin, delta, drag.pane.sign(), min, max);
                }
            },
            onpointerup: move |_| pane_drag.set(None),
            onpointerleave: move |_| pane_drag.set(None),

            aside { class: "kit-wbs__side", "aria-label": "Workspace",
                button {
                    r#type: "button",
                    class: "kit-wbs__fold",
                    "aria-expanded": if sidebar_open() { "true" } else { "false" },
                    "aria-label": if sidebar_open() { "Fold sidebar" } else { "Expand sidebar" },
                    onclick: move |_| sidebar_open.set(!sidebar_open()),
                    "≡"
                }
                if sidebar_open() {
                    p { class: "kit-wbs__workspace", dir: "auto", "{workspace}" }
                    input {
                        r#type: "search",
                        class: "kit-wbs__search",
                        "aria-label": "Search chats",
                        placeholder: "Search chats",
                        value: "{search}",
                        oninput: move |event: FormEvent| search.set(event.value()),
                    }
                }
                ul { class: "kit-wbs__chats", "aria-label": "Chats",
                    for chat in shown_chats.iter() {
                        {
                            let key = chat.id.clone();
                            let title = chat.title.clone();
                            let initial: String = chat.title.chars().take(1).collect();
                            let word = chat.state.word();
                            let scope = chat.scope.clone();
                            let nav_title = title.clone();
                            rsx! {
                                li { key: "{key}",
                                    button {
                                        r#type: "button",
                                        class: "kit-wbs__chat",
                                        "aria-label": "{title}, {scope}, {word}",
                                        "data-state": word,
                                        onclick: move |_| {
                                            if let Some(navigate) = on_navigate {
                                                navigate.call(nav_title.clone());
                                            }
                                        },
                                        span { class: "kit-wbs__chat-initial", "aria-hidden": "true", "{initial}" }
                                        span { class: "kit-wbs__chat-text",
                                            span { class: "kit-wbs__chat-title", dir: "auto", "{title}" }
                                            span { class: "kit-wbs__chat-scope", "{scope}, {word}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                span { class: "kit-wbs__me", "aria-label": "Account", "{initials}" }
            }

            div { class: "kit-wbs__chat-pane",
                div { class: "kit-wbs__switch", role: "group", "aria-label": "Chat or workflow",
                    button {
                        r#type: "button",
                        "aria-pressed": if phone_workflow() { "false" } else { "true" },
                        onclick: move |_| phone_workflow.set(false),
                        "Chat"
                        if question_open {
                            span { class: "kit-wbs__marker", "aria-hidden": "true" }
                            span { class: "kit-sr", " (question waiting)" }
                        }
                    }
                    button {
                        r#type: "button",
                        "aria-pressed": if phone_workflow() { "true" } else { "false" },
                        onclick: move |_| phone_workflow.set(true),
                        "Workflow"
                    }
                }
                section { class: "kit-wbs__chat-main", "aria-label": "Chat",
                    header { class: "kit-wbs__chat-head",
                        h2 { class: "kit-wbs__assistant", dir: "auto", "{assistant_name}" }
                        button {
                            r#type: "button",
                            class: "kit-wbs__icon-btn",
                            "aria-label": "Chat history",
                            onclick: move |_| {
                                if let Some(navigate) = on_navigate {
                                    navigate.call("History".to_string());
                                }
                            },
                            "History"
                        }
                        button {
                            r#type: "button",
                            class: "kit-wbs__icon-btn",
                            "aria-label": "New chat",
                            onclick: move |_| {
                                if let Some(navigate) = on_navigate {
                                    navigate.call("New chat".to_string());
                                }
                            },
                            "New"
                        }
                    }
                    div { class: "kit-wbs__thread", role: "log", "aria-live": "polite", "aria-busy": loading.then_some("true"),
                        if loading {
                            Skeleton { width: "60%", height: "40px" }
                            Skeleton { width: "100%", height: "120px" }
                        } else if empty {
                            p { class: "kit-wbs__note", "Describe the automation you want. The assistant builds it here, then tests it with sample rows." }
                        } else {
                            if !prompt.is_empty() {
                                div { class: "kit-wbs__msg kit-wbs__msg--person",
                                    p { class: "kit-wbs__text", dir: "auto", "{prompt}" }
                                }
                            }
                            for (index, message) in messages.iter().enumerate() {
                                {
                                    let key = message.id.clone();
                                    let streaming = building
                                        && message.speaker == Speaker::Assistant
                                        && index + 1 == messages.len();
                                    let author = match message.speaker {
                                        Speaker::Person => "You".to_string(),
                                        Speaker::Assistant => assistant_name.clone(),
                                    };
                                    let speaker = match message.speaker {
                                        Speaker::Person => "person",
                                        Speaker::Assistant => "assistant",
                                    };
                                    rsx! {
                                        div { key: "{key}", class: "kit-wbs__msg", "data-speaker": speaker,
                                            "data-streaming": streaming.then_some("true"),
                                            span { class: "kit-wbs__author", "{author}" }
                                            {message_body(&message.body, streaming, sheet)}
                                        }
                                    }
                                }
                            }
                            if let Some(question) = question_block.clone() {
                                section { class: "kit-wbs__question", role: "group", "aria-label": "Question",
                                    p { class: "kit-wbs__text", dir: "auto", "{question.text}" }
                                    if let Some(note) = question.note.clone() {
                                        p { class: "kit-wbs__note", "{note}" }
                                    }
                                    if let Some(line) = answer_line.clone() {
                                        p { class: "kit-wbs__answer-line", "You chose: {line}" }
                                    } else {
                                        div { class: "kit-wbs__answers",
                                            for action in question.action_list.iter() {
                                                {
                                                    let block = question.block_id.clone();
                                                    let action_id = action.action_id.clone();
                                                    let label = action.label.clone();
                                                    let shown = action.label.clone();
                                                    let run = action.run;
                                                    rsx! {
                                                        button {
                                                            key: "{action_id}",
                                                            r#type: "button",
                                                            class: "kit-wbs__answer",
                                                            onclick: move |_| {
                                                                answered.set(Some(label.clone()));
                                                                if let Some(resolve) = on_resolve {
                                                                    resolve.call((block.clone(), action_id.clone()));
                                                                }
                                                                if let (Some(mode), Some(start)) = (run, on_run) {
                                                                    start.call(mode);
                                                                }
                                                            },
                                                            "{shown}"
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
                StudioComposer {
                    on_send: move |text: String| {
                        if let Some(submit) = on_prompt {
                            submit.call(text);
                        }
                    },
                    on_command: move |command: SlashCommand| run_command(command),
                }
                {edge_handle(Pane::Chat, chat_px, "kit-wbs__edge-handle--chat", pane_drag, sizes)}
            }

            div { class: "kit-wbs__canvas",
                div { class: "kit-wbs__bar",
                    nav { class: "kit-wbs__crumbs", "aria-label": "Breadcrumb",
                        ol {
                            for (index, crumb) in workflow.path.iter().enumerate() {
                                li { key: "{index}", dir: "auto", "{crumb}" }
                            }
                        }
                    }
                    span { class: "kit-wbs__status", "data-status": status_slug,
                        span { class: "kit-wbs__status-word", "{status_word}" }
                        if let Some(note) = status_note.clone() {
                            span { class: "kit-wbs__status-note", title: "{note}", "{note}" }
                        }
                    }
                    Button {
                        variant: ButtonVariant::Primary,
                        label: "Publish",
                        onclick: move |_| {
                            if let Some(publish) = on_publish {
                                publish.call(());
                            }
                        },
                    }
                }

                div {
                    id: "{board_id}",
                    class: "kit-wbs__board",
                    role: "group",
                    tabindex: "-1",
                    "aria-label": "Steps of {workflow.title}",
                    "aria-busy": loading.then_some("true"),
                    "aria-describedby": "{id}-hint",
                    onmounted: move |event: Event<MountedData>| {
                        board_mount.set(Some(event.data()));
                        let observed = board_id.clone();
                        spawn(async move {
                            each_resize(&observed, move || {
                                with_board(board_mount, move |board| {
                                    narrow.set(board.0 < NARROW_BOARD);
                                    if *fitted.peek() {
                                        view.set(fit_view(*world.peek(), board));
                                    }
                                });
                            })
                            .await;
                        });
                    },
                    onpointerdown: move |event: PointerEvent| {
                        if event.trigger_button() != Some(MouseButton::Primary) {
                            return;
                        }
                        let point = event.client_coordinates();
                        let current = *view.peek();
                        pan_drag.set(Some(PanDrag {
                            x: point.x,
                            y: point.y,
                            origin_x: current.pan_x,
                            origin_y: current.pan_y,
                        }));
                        moved.set(false);
                    },
                    onpointermove: move |event: PointerEvent| {
                        let Some(drag) = pan_drag() else {
                            return;
                        };
                        let point = event.client_coordinates();
                        let (dx, dy) = (point.x - drag.x, point.y - drag.y);
                        if !moved() && dx.abs() + dy.abs() > DRAG_SLOP {
                            moved.set(true);
                            following.set(false);
                            fitted.set(false);
                        }
                        if moved() {
                            let zoom = view.peek().zoom;
                            view.set(View {
                                pan_x: drag.origin_x + dx,
                                pan_y: drag.origin_y + dy,
                                zoom,
                            });
                        }
                    },
                    onpointerup: move |_| pan_drag.set(None),
                    onpointerleave: move |_| pan_drag.set(None),
                    onkeydown: move |event: KeyboardEvent| {
                        let dir = match event.key() {
                            Key::ArrowUp => Some(Dir::Up),
                            Key::ArrowDown => Some(Dir::Down),
                            Key::ArrowLeft => Some(Dir::Left),
                            Key::ArrowRight => Some(Dir::Right),
                            _ => None,
                        };
                        if let Some(dir) = dir {
                            event.prevent_default();
                            if let Some(next) = nearest_step(&board_centres, focus_at, dir) {
                                move_focus(next);
                            }
                            return;
                        }
                        match event.key() {
                            Key::Home => {
                                event.prevent_default();
                                move_focus(0);
                            }
                            Key::End => {
                                event.prevent_default();
                                move_focus(board_keys.len().saturating_sub(1));
                            }
                            Key::Enter => {
                                event.prevent_default();
                                if let Some(key) = board_keys.get(focus_at) {
                                    pick(key.clone(), Some(LogSide::Input));
                                }
                            }
                            Key::Escape => focus_id(&board_key_id),
                            _ => {}
                        }
                    },
                    span { id: "{id}-hint", class: "kit-sr", "Use the arrow keys to move between steps. Enter shows the step's data." }

                    if workflow.steps.is_empty() && loading {
                        for index in 0..3 {
                            {
                                let left = EDGE_PAD + index as f64 * (CARD_W + COL_GAP);
                                let top = EDGE_PAD + TAG_ROOM;
                                let style = format!("left:{left}px;top:{top}px;");
                                rsx! {
                                    span { key: "{index}", class: "kit-wbs__ph", style: "{style}",
                                        Skeleton { width: "200px", height: "96px", radius: "12px" }
                                    }
                                }
                            }
                        }
                    }
                    if workflow.steps.is_empty() && !loading {
                        p { class: "kit-wbs__invite", "Describe the automation in the chat. Its steps appear here." }
                    }

                    div {
                        class: "kit-wbs__world",
                        "data-narrow": is_narrow.then_some("true"),
                        style: "width:{world_w}px;height:{world_h}px;transform:translate({view_now.pan_x}px,{view_now.pan_y}px) scale({view_now.zoom});",
                        svg {
                            class: "kit-wbs__links",
                            width: "{world_w}",
                            height: "{world_h}",
                            view_box: "0 0 {world_w} {world_h}",
                            "aria-hidden": "true",
                            for edge in drawn.iter() {
                                path {
                                    key: "{edge.key}",
                                    class: "kit-wbs__edge",
                                    d: "{edge.d}",
                                    "data-skipped": edge.skipped.then_some("true"),
                                    "data-live": edge.live.then_some("true"),
                                    "data-building": building.then_some("true"),
                                    style: "--kit-wbs-i:{edge.target};",
                                }
                            }
                        }
                        for edge in drawn.iter() {
                            {
                                let (mx, my) = edge.mid;
                                let style = format!("left:{mx}px;top:{my}px;");
                                let label = edge.label.clone();
                                let key = format!("{}-label", edge.key);
                                rsx! {
                                    span { key: "{key}", class: "kit-wbs__edge-label", "data-skipped": edge.skipped.then_some("true"), style: "{style}", "{label}" }
                                }
                            }
                        }
                        for (index, step) in workflow.steps.iter().enumerate() {
                            if heads[index] {
                                {
                                    let (x, y) = origins[index];
                                    let tone = tone_of(&workflow.groups, &step.kind).index();
                                    let name = step.kind.clone();
                                    let style = format!("left:{x}px;top:{}px;", y - 24.0);
                                    let key = format!("g{index}");
                                    rsx! {
                                        span { key: "{key}", class: "kit-wbs__group-tag", "data-tone": "{tone}", dir: "auto", style: "{style}", "{name}" }
                                    }
                                }
                            }
                        }
                        for (index, step) in workflow.steps.iter().enumerate() {
                            {
                                let (x, y) = origins[index];
                                let key = step.step_key.clone();
                                let dom = format!("{id}-step-{index}");
                                let name = step_name(step, format_duration);
                                let focused = index == focus_at;
                                let is_selected = selected_at == Some(index);
                                let tone = tone_of(&workflow.groups, &step.kind).index();
                                let pick_key = key.clone();
                                let focus_key = key.clone();
                                let summary = match step.state {
                                    StepState::Skipped => format!(
                                        "Skipped: {}",
                                        step.skip_reason.clone().unwrap_or_default()
                                    ),
                                    _ => step.summary.clone(),
                                };
                                let detail = match step.state {
                                    StepState::Done | StepState::Failed => format!(
                                        "{} items, {}",
                                        step.items_out,
                                        step.duration_ms.map(format_duration).unwrap_or_default()
                                    ),
                                    _ => String::new(),
                                };
                                let style = format!("left:{x}px;top:{y}px;--kit-wbs-i:{index};");
                                let icon = step.icon.clone();
                                let provider = step.provider.clone();
                                let title = step.title.clone();
                                let mark = step.state.word();
                                let running = step.state == StepState::Running;
                                let changed = step.changed;
                                rsx! {
                                    button {
                                        key: "{key}",
                                        id: "{dom}",
                                        r#type: "button",
                                        class: "kit-wbs__step",
                                        "data-state": step.state.slug(),
                                        "data-group": "{tone}",
                                        "data-selected": is_selected.then_some("true"),
                                        "data-changed": changed.then_some("true"),
                                        "data-building": building.then_some("true"),
                                        "aria-label": "{name}",
                                        "aria-current": is_selected.then_some("true"),
                                        tabindex: if focused { "0" } else { "-1" },
                                        style: "{style}",
                                        onfocus: move |_| focus.set(Some(focus_key.clone())),
                                        onclick: move |_| {
                                            if !moved() {
                                                pick(pick_key.clone(), Some(LogSide::Input));
                                            }
                                        },
                                        span { class: "kit-wbs__provider",
                                            span { class: "kit-wbs__icon", "aria-hidden": "true", "{icon}" }
                                            span { dir: "auto", "{provider}" }
                                        }
                                        span { class: "kit-wbs__title-row",
                                            span { class: "kit-wbs__title", dir: "auto", title: "{title}", "{title}" }
                                            span { class: "kit-wbs__mark", "{mark}" }
                                        }
                                        span { class: "kit-wbs__summary", dir: "auto", "data-running": running.then_some("true"), "{summary}" }
                                        if !detail.is_empty() {
                                            span { class: "kit-wbs__foot", "{detail}" }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "kit-wbs__run",
                        Button {
                            variant: ButtonVariant::Primary,
                            label: "Test workflow",
                            disabled: loading || empty || workflow.steps.is_empty(),
                            onclick: move |_| {
                                if let Some(run) = on_run {
                                    run.call(RunMode::Sample);
                                }
                            },
                        }
                    }
                    div { class: "kit-wbs__view", role: "group", "aria-label": "View",
                        button {
                            r#type: "button",
                            "aria-label": "Zoom out",
                            onclick: move |_| zoom_to(zoom_by(view.peek().zoom, -ZOOM_STEP)),
                            "−"
                        }
                        button {
                            r#type: "button",
                            "aria-label": "Zoom in",
                            onclick: move |_| zoom_to(zoom_by(view.peek().zoom, ZOOM_STEP)),
                            "+"
                        }
                        button {
                            r#type: "button",
                            "aria-label": "Fit to view",
                            onclick: move |_| fit_now(),
                            "Fit"
                        }
                        button {
                            r#type: "button",
                            "aria-pressed": if following() { "true" } else { "false" },
                            onclick: move |_| following.set(!following()),
                            "Follow"
                        }
                    }
                }

                Dialog {
                    open: Some(sheet_now.is_some()),
                    onopenchange: move |next: bool| {
                        if !next {
                            sheet.set(None);
                        }
                    },
                    contained: true,
                    title: rsx! { "{sheet_title}" },
                    description: Some(rsx! { "{sheet_at}" }),
                    if let Some(sheet_data) = sheet_now.clone() {
                        {table_node(&sheet_data.table)}
                    }
                }

                section {
                    class: "kit-wbs__logs",
                    "aria-label": "Logs",
                    style: "{logs_style}",
                    "data-folded": (!logs_open()).then_some("true"),
                    if logs_open() {
                        {edge_handle(Pane::Logs, logs_px, "kit-wbs__edge-handle--row", pane_drag, sizes)}
                    }
                    header { class: "kit-wbs__logs-head",
                        button {
                            r#type: "button",
                            class: "kit-wbs__logs-toggle",
                            "aria-expanded": if logs_open() { "true" } else { "false" },
                            onclick: move |_| logs_open.set(!logs_open()),
                            "Logs"
                        }
                        span { class: "kit-wbs__tag", "{log_tag}" }
                    }
                    if logs_open() {
                        if let Some(line) = summary_line.clone() {
                            p { class: "kit-wbs__summary-line", role: "status", "{line}" }
                        }
                        if !workflow.steps.is_empty() || loading {
                            div { class: "kit-wbs__logs-body", "data-narrow": is_narrow.then_some("true"), style: "{logs_body_style}",
                                div { class: "kit-wbs__steps-list",
                                    if loading {
                                        Skeleton { width: "100%", height: "28px" }
                                        Skeleton { width: "100%", height: "28px" }
                                        Skeleton { width: "100%", height: "28px" }
                                    } else {
                                        for (index, row) in logs.iter().enumerate() {
                                            {
                                                let tone = tone_of(&workflow.groups, &row.group).index();
                                                let row_key = row.step_key.clone();
                                                let pressed = selected_at.is_some_and(|at| {
                                                    workflow.steps.get(at).is_some_and(|s| s.step_key == row.step_key)
                                                });
                                                let duration = row.duration_ms.map(format_duration).unwrap_or_default();
                                                let title = row.title.clone();
                                                let group = row.group.clone();
                                                let head = log_head_flags.get(index).copied().unwrap_or(false);
                                                let key = format!("row{index}");
                                                rsx! {
                                                    Fragment { key: "{key}",
                                                        if head {
                                                            p { class: "kit-wbs__group-head", "data-tone": "{tone}", dir: "auto", "{group}" }
                                                        }
                                                        button {
                                                            r#type: "button",
                                                            class: "kit-wbs__log-row",
                                                            "aria-pressed": if pressed { "true" } else { "false" },
                                                            onclick: move |_| pick(row_key.clone(), Some(LogSide::Input)),
                                                            span { class: "kit-wbs__log-title", dir: "auto", "{title}" }
                                                            span { class: "kit-wbs__log-dur", "{duration}" }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    if runs.is_empty() && !workflow.steps.is_empty() && !loading {
                                        p { class: "kit-wbs__note", "The next test run uses sample rows." }
                                    }
                                }
                                {edge_handle(Pane::List, list_px, "kit-wbs__edge-handle--col", pane_drag, sizes)}
                                {
                                    let at = selected_at.and_then(|index| workflow.steps.get(index));
                                    let side_index = if log_side() == LogSide::Input { 0 } else { 1 };
                                    rsx! {
                                        section { class: "kit-wbs__data", "aria-label": "Step data",
                                            {match at {
                                                None => rsx! { p { class: "kit-wbs__note", "Select a step to see its data." } },
                                                Some(step) => {
                                                    let rows = if side_index == 0 { step.input_rows.clone() } else { step.output_rows.clone() };
                                                    let count_in = step.items_in;
                                                    let count_out = step.items_out;
                                                    let source = step.source.clone().unwrap_or_default();
                                                    let sheet_match = step.source.as_ref().and_then(|name| {
                                                        sheets.iter().find(|s| &s.name == name).map(|s| s.name.clone())
                                                    });
                                                    let idle = match step.state {
                                                        StepState::Skipped => step.skip_reason.clone().unwrap_or_else(|| "Skipped.".to_string()),
                                                        StepState::Pending => "This step has not run yet.".to_string(),
                                                        _ => String::new(),
                                                    };
                                                    let has_rows = !rows.rows.is_empty();
                                                    let title = step.title.clone();
                                                    let labelled_input = format!("{id}-tab-input");
                                                    let labelled_output = format!("{id}-tab-output");
                                                    let labelled_by = if side_index == 0 { labelled_input.clone() } else { labelled_output.clone() };
                                                    let base_input = id.clone();
                                                    let base_output = id.clone();
                                                    rsx! {
                                                        div { class: "kit-wbs__data-head",
                                                            h3 { class: "kit-wbs__data-title", dir: "auto", "{title}" }
                                                            if let Some(name) = sheet_match {
                                                                button {
                                                                    r#type: "button",
                                                                    class: "kit-wbs__tag kit-wbs__tag--link",
                                                                    dir: "auto",
                                                                    onclick: move |_| sheet.set(Some(name.clone())),
                                                                    "{source}"
                                                                }
                                                            } else {
                                                                span { class: "kit-wbs__tag", dir: "auto", "{source}" }
                                                            }
                                                        }
                                                        div { class: "kit-wbs__tabs", role: "tablist", "aria-label": "Step rows",
                                                            button {
                                                                r#type: "button",
                                                                id: "{labelled_input}",
                                                                role: "tab",
                                                                "aria-selected": if side_index == 0 { "true" } else { "false" },
                                                                "aria-controls": "{id}-panel",
                                                                tabindex: if side_index == 0 { "0" } else { "-1" },
                                                                onclick: move |_| log_side.set(LogSide::Input),
                                                                onkeydown: move |event: KeyboardEvent| {
                                                                    if matches!(event.key(), Key::ArrowLeft | Key::ArrowRight) {
                                                                        event.prevent_default();
                                                                        let next = tab_after_move(side_index, 2, event.key() == Key::ArrowRight);
                                                                        log_side.set(side_of(next));
                                                                        focus_after_frame(&tab_dom(&base_input, next));
                                                                    }
                                                                },
                                                                "Input ({count_in})"
                                                            }
                                                            button {
                                                                r#type: "button",
                                                                id: "{labelled_output}",
                                                                role: "tab",
                                                                "aria-selected": if side_index == 1 { "true" } else { "false" },
                                                                "aria-controls": "{id}-panel",
                                                                tabindex: if side_index == 1 { "0" } else { "-1" },
                                                                onclick: move |_| log_side.set(LogSide::Output),
                                                                onkeydown: move |event: KeyboardEvent| {
                                                                    if matches!(event.key(), Key::ArrowLeft | Key::ArrowRight) {
                                                                        event.prevent_default();
                                                                        let next = tab_after_move(side_index, 2, event.key() == Key::ArrowRight);
                                                                        log_side.set(side_of(next));
                                                                        focus_after_frame(&tab_dom(&base_output, next));
                                                                    }
                                                                },
                                                                "Output ({count_out})"
                                                            }
                                                        }
                                                        div { class: "kit-wbs__panel", id: "{id}-panel", role: "tabpanel", tabindex: "0", "aria-labelledby": "{labelled_by}",
                                                            if has_rows {
                                                                {table_node(&rows)}
                                                            } else if !idle.is_empty() {
                                                                p { class: "kit-wbs__note", "{idle}" }
                                                            } else {
                                                                p { class: "kit-wbs__note", "No rows." }
                                                            }
                                                        }
                                                    }
                                                }
                                            }}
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
