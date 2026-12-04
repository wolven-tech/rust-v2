//! Component layer of the step loop row: the row, its step cards, artifact tiles and the
//! open card. The data types and pure logic live in the parent module.

use dioxus::prelude::*;

use super::*;
use crate::agents::single_run_status_card::initial_of;
use crate::internal::{
    KIT_CSS, class_list, focus_after_frame, focus_id, next_id, use_element_width,
};

const CSS: Asset = asset!("/assets/step-loop-row.css");

/// One drawn loop, ready to render.
#[derive(Clone, Debug, PartialEq)]
struct ArcView {
    key: String,
    index: usize,
    style: String,
    count: u32,
    name: String,
    dim: bool,
    expanded: bool,
    target: Open,
    selection: Selection,
}

#[component]
pub fn StepLoopRow(
    steps: Vec<Step>,
    #[props(default)] loops: Vec<Loop>,
    #[props(default)] artifacts: Vec<Artifact>,
    #[props(default = "Agent loop".to_string(), into)] title: String,
    #[props(default, into)] subtitle: Option<String>,
    #[props(default)] root_logo: Option<Element>,
    #[props(default)] iteration: Option<u32>,
    #[props(default)] format_duration: Option<Callback<u64, String>>,
    #[props(default)] on_select: Option<EventHandler<Option<Selection>>>,
    #[props(default)] children: Option<Element>,
    #[props(default)] class_name: String,
) -> Element {
    let id = use_hook(|| format!("kit-slr-{}", next_id()));
    let steps = dedupe_steps(&steps);
    let drawn = drawn_loops(&steps, &loops);
    let tiles = if steps.is_empty() {
        Vec::new()
    } else {
        artifacts
    };
    let layout = row_layout(use_element_width(id.clone()), steps.len());
    let stacked = layout == RowLayout::Stacked;
    let (gap_px, scale) = match layout {
        RowLayout::Row { gap_px, scale } => (gap_px, scale),
        RowLayout::Stacked => (GAP_MAX_PX, 1.0),
    };
    let max_level = drawn.len().saturating_sub(1) as u32;
    let (reserve_px, gutter_px) = if drawn.is_empty() {
        (0, 0)
    } else {
        let depth = DEPTH_BASE_PX + DEPTH_STEP_PX * max_level;
        (
            ARC_TOP_PX + depth + BUBBLE_HALF_PX,
            depth + BUBBLE_HALF_PX + 4,
        )
    };
    let root_style = format!(
        "--slr-n: {}; --slr-gap: {gap_px:.1}px; --slr-scale: {scale:.4}; --slr-gutter: {gutter_px}px; --slr-arc-h: {reserve_px}px",
        steps.len().max(1)
    );
    let layout_key = if stacked { "stacked" } else { "row" };
    let class = class_list(&format!("kit-slr kit-slr--{layout_key}"), &class_name);

    let mut open = use_signal(|| None::<Open>);
    let mut hover = use_signal(|| None::<Focus>);
    let current = open();
    let hovered = hover();

    let root_for_close = id.clone();
    let close = Callback::new(move |_: ()| {
        let Some(target) = open() else {
            return;
        };
        open.set(None);
        focus_after_frame(&trigger_id(&root_for_close, &target));
        if let Some(handler) = &on_select {
            handler.call(None);
        }
    });
    let toggle = Callback::new(move |(target, selection): (Open, Selection)| {
        if open() == Some(target) {
            close.call(());
        } else {
            open.set(Some(target));
            if let Some(handler) = &on_select {
                handler.call(Some(selection));
            }
        }
    });
    let hover_cb = Callback::new(move |focus: Option<Focus>| hover.set(focus));

    let lit = hovered.map(|focus| lit_for(&steps, &drawn, &tiles, focus));
    let (step_dims, loop_dims, tile_dims): (Vec<bool>, Vec<bool>, Vec<bool>) = match &lit {
        Some(lit) => (
            lit.steps.iter().map(|on| !on).collect(),
            lit.loops.iter().map(|on| !on).collect(),
            lit.artifacts.iter().map(|on| !on).collect(),
        ),
        None => (
            vec![false; steps.len()],
            vec![false; drawn.len()],
            vec![false; tiles.len()],
        ),
    };

    let root_id = id.clone();
    let step_labels: Vec<String> = steps.iter().map(|step| step.label.clone()).collect();
    let returns: Vec<u32> = steps
        .iter()
        .map(|step| returns_to(&drawn, &step.step_key))
        .collect();
    let arcs: Vec<ArcView> = drawn
        .iter()
        .enumerate()
        .map(|(k, routine)| {
            let pad = if routine.from == routine.to {
                SELF_LOOP_PAD_PX
            } else {
                0
            };
            ArcView {
                key: routine.key.clone(),
                index: k,
                style: format!(
                    "--slr-from: {}; --slr-to: {}; --slr-level: {k}; --slr-pad: {pad}px",
                    routine.from, routine.to
                ),
                count: routine.source.count,
                name: loop_name(
                    &routine.source,
                    &step_labels[routine.from],
                    &step_labels[routine.to],
                ),
                dim: loop_dims[k],
                expanded: current == Some(Open::Loop(k)),
                target: Open::Loop(k),
                selection: Selection::Loop(routine.source.clone()),
            }
        })
        .collect();
    let tile_labels: Vec<Option<String>> = tiles
        .iter()
        .map(|artifact| {
            artifact
                .step_key
                .as_ref()
                .and_then(|key| steps.iter().find(|step| &step.step_key == key))
                .map(|step| step.label.clone())
        })
        .collect();

    let elapsed_total = steps.iter().any(|step| step.elapsed_ms.is_some()).then(|| {
        fmt_ms(
            format_duration,
            steps.iter().filter_map(|s| s.elapsed_ms).sum(),
        )
    });
    let token_total = steps.iter().any(|step| step.tokens.is_some()).then(|| {
        format!(
            "{} tokens",
            format_tokens(steps.iter().filter_map(|s| s.tokens).sum())
        )
    });
    let run_text = run_word(&steps);
    let run_key = run_state_key(&steps);
    let iteration_text = format!(
        "Iteration {}",
        iteration.unwrap_or_else(|| default_iteration(&drawn))
    );
    let title_text = title.clone();
    let subtitle_text = subtitle.clone();

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            id: "{id}",
            class: "{class}",
            style: "{root_style}",
            "data-layout": layout_key,
            onkeydown: move |event: KeyboardEvent| {
                if event.key() == Key::Escape && open().is_some() {
                    event.prevent_default();
                    close.call(());
                }
            },
            header { class: "kit-slr__head",
                div { class: "kit-slr__ident",
                    if let Some(logo) = root_logo {
                        span { class: "kit-slr__root-logo", "aria-hidden": "true", {logo} }
                    }
                    h3 { class: "kit-slr__title", {title_text} }
                    if let Some(sub) = subtitle_text {
                        span { class: "kit-slr__subtitle", {sub} }
                    }
                }
                div { class: "kit-slr__stats",
                    if let Some(total) = elapsed_total {
                        span { class: "kit-slr__figure", {total} }
                    }
                    if let Some(tokens) = token_total {
                        span { class: "kit-slr__figure", {tokens} }
                    }
                    span { class: "kit-slr__iter", {iteration_text} }
                    span {
                        class: "kit-slr__run",
                        role: "status",
                        "aria-live": "polite",
                        "data-state": run_key,
                        {run_text}
                    }
                }
            }
            div { class: "kit-slr__track",
                ol { class: "kit-slr__steps", "aria-label": "Steps",
                    for (index, step) in steps.iter().cloned().enumerate() {
                        StepCard {
                            key: "{index}-{step.step_key}",
                            root: id.clone(),
                            index,
                            total: steps.len(),
                            step,
                            returns: returns[index],
                            expanded: current == Some(Open::Step(index)),
                            dimmed: step_dims[index],
                            stacked,
                            format: format_duration,
                            on_toggle: toggle,
                            on_hover: hover_cb,
                        }
                    }
                }
                if !arcs.is_empty() {
                    div { class: "kit-slr__arcs",
                        for arc in arcs.iter().cloned() {
                            div {
                                key: "{arc.key}-{arc.count}",
                                class: "kit-slr__arc-wrap",
                                style: "{arc.style}",
                                span {
                                    class: "kit-slr__line",
                                    "aria-hidden": "true",
                                    "data-taken": (arc.count > 0).then_some("true"),
                                    "data-dim": arc.dim.then_some("true"),
                                }
                                button {
                                    id: "{root_id}-loop-{arc.index}",
                                    class: "kit-slr__count",
                                    r#type: "button",
                                    "aria-label": "{arc.name}",
                                    "aria-expanded": if arc.expanded { "true" } else { "false" },
                                    "data-count-zero": (arc.count == 0).then_some("true"),
                                    "data-dim": arc.dim.then_some("true"),
                                    onclick: move |_| {
                                        toggle.call((arc.target, arc.selection.clone()));
                                    },
                                    onmouseenter: move |_| hover_cb.call(Some(Focus::Loop(arc.index))),
                                    onmouseleave: move |_| hover_cb.call(None),
                                    span { key: "{arc.count}", class: "kit-slr__count-value", {arc.count.to_string()} }
                                }
                            }
                        }
                    }
                }
            }
            if !tiles.is_empty() {
                ul { class: "kit-slr__tiles",
                    for (index, artifact) in tiles.iter().cloned().enumerate() {
                        ArtifactTile {
                            key: "{index}-{artifact.artifact_key}",
                            root: id.clone(),
                            index,
                            artifact,
                            step_label: tile_labels[index].clone(),
                            expanded: current == Some(Open::Artifact(index)),
                            dimmed: tile_dims[index],
                            on_toggle: toggle,
                        }
                    }
                }
            }
            if let Some(slot) = children {
                div { class: "kit-slr__slot", {slot} }
            }
            if let Some(target) = current {
                DetailCard {
                    root: id.clone(),
                    target,
                    steps: steps.clone(),
                    drawn: drawn.clone(),
                    artifacts: tiles.clone(),
                    format_duration,
                    on_close: close,
                }
            }
        }
    }
}

#[component]
fn StepCard(
    root: String,
    index: usize,
    total: usize,
    step: Step,
    returns: u32,
    expanded: bool,
    dimmed: bool,
    stacked: bool,
    format: Option<Callback<u64, String>>,
    on_toggle: Callback<(Open, Selection)>,
    on_hover: Callback<Option<Focus>>,
) -> Element {
    let trigger = trigger_id(&root, &Open::Step(index));
    let queued = step.status == StepStatus::Queued;
    let elapsed = match (queued, step.elapsed_ms) {
        (true, _) | (_, None) => String::new(),
        (false, Some(ms)) => fmt_ms(format, ms),
    };
    let token_figure = match (queued, step.tokens) {
        (true, _) | (_, None) => String::new(),
        (false, Some(n)) => format_tokens(n),
    };
    let name = step_name(&step, index + 1, total, &elapsed, &token_figure, returns);
    let tokens_text = if queued {
        "–".to_string()
    } else {
        token_figure.clone()
    };
    let summary = step_summary(&step);
    let color = agent_color(&step.agent, &step.step_key);
    let mark = initial_of(step.agent.agent_key.as_deref().unwrap_or(&step.step_key));
    let model_name = step.model.name.clone();
    let model_mark = step
        .model
        .logo
        .clone()
        .unwrap_or_else(|| initial_of(&step.model.name));
    let model_is_image = step.model.logo.is_some();
    let progress = progress_fraction(step.progress);
    let running = step.status == StepStatus::Running;
    let fill_class = if progress.is_some() {
        "kit-slr__fill"
    } else {
        "kit-slr__fill kit-slr__fill--sweep"
    };
    let fill_style = progress
        .map(|p| format!("--slr-p: {p:.4}"))
        .unwrap_or_default();
    let glyph = step.status.glyph();
    let state = step.status.as_str();
    let expanded_attr = if expanded { "true" } else { "false" };
    let focus_root = root.clone();
    let open_target = Open::Step(index);
    let click_step = step.clone();
    let tools: Vec<ToolRef> = step.tools.iter().take(3).cloned().collect();
    let label = step.label.clone();
    let step_dim = dimmed.then_some("true");

    rsx! {
        li { class: "kit-slr__cell", style: "--slr-i: {index}",
            button {
                id: "{trigger}",
                class: "kit-slr__step",
                r#type: "button",
                "data-state": state,
                "data-dim": step_dim,
                "aria-expanded": expanded_attr,
                "aria-label": "{name}",
                style: "--slr-agent: {color}",
                onclick: move |_| {
                    on_toggle.call((open_target, Selection::Step(click_step.clone())));
                },
                onkeydown: move |event: KeyboardEvent| {
                    let key = match event.key() {
                        Key::ArrowLeft => "ArrowLeft",
                        Key::ArrowRight => "ArrowRight",
                        Key::ArrowUp => "ArrowUp",
                        Key::ArrowDown => "ArrowDown",
                        Key::Home => "Home",
                        Key::End => "End",
                        _ => "",
                    };
                    if let Some(next) = move_step(total, index, key, stacked) {
                        event.prevent_default();
                        focus_id(&format!("{focus_root}-step-{next}"));
                    }
                },
                onmouseenter: move |_| on_hover.call(Some(Focus::Step(index))),
                onmouseleave: move |_| on_hover.call(None),
                if running {
                    span { class: "kit-slr__bar", "aria-hidden": "true",
                        span { class: "{fill_class}", style: "{fill_style}" }
                    }
                }
                span { class: "kit-slr__name-line", "aria-hidden": "true",
                    span { class: "kit-slr__mark", {mark} }
                    span { class: "kit-slr__label", {label} }
                    if !model_name.is_empty() {
                        span { class: "kit-slr__model",
                            if model_is_image {
                                span { class: "kit-slr__model-mark",
                                    img { src: "{model_mark}", alt: "" }
                                }
                            } else {
                                span { class: "kit-slr__model-mark", {model_mark} }
                            }
                            span { class: "kit-slr__model-name", {model_name} }
                        }
                    }
                    span { class: "kit-slr__glyph", {glyph} }
                }
                span { class: "kit-slr__summary", "aria-hidden": "true", {summary} }
                span { class: "kit-slr__foot", "aria-hidden": "true",
                    span { class: "kit-slr__tokens", {tokens_text} }
                    if !tools.is_empty() {
                        span { class: "kit-slr__tools",
                            for tool in tools {
                                span { class: "kit-slr__tool-tile", title: "{tool.name}",
                                    if let Some(src) = tool.logo.clone() {
                                        img { src: src, alt: "" }
                                    } else {
                                        {initial_of(&tool.name)}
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
fn ArtifactTile(
    root: String,
    index: usize,
    artifact: Artifact,
    step_label: Option<String>,
    expanded: bool,
    dimmed: bool,
    on_toggle: Callback<(Open, Selection)>,
) -> Element {
    let trigger = trigger_id(&root, &Open::Artifact(index));
    let status = artifact.status.clone().unwrap_or_default();
    let pending = status == "pending";
    let is_log = artifact.kind == ArtifactKind::Log;
    let kind = if is_log { "log" } else { "screenshot" };
    let mut name_parts = vec![artifact.title.clone()];
    if !status.is_empty() {
        name_parts.push(status.clone());
    }
    if let Some(label) = &step_label {
        name_parts.push(format!("from {label}"));
    }
    let name = name_parts.join(", ");
    let show_lines = !pending && is_log && !artifact.lines.is_empty();
    let image = if pending || is_log {
        None
    } else {
        artifact.source.clone()
    };
    let show_placeholder = !show_lines && image.is_none();
    let lines: Vec<String> = artifact.lines.iter().take(3).cloned().collect();
    let mark_source = artifact.source_logo.clone();
    let mark_text = initial_of(step_label.as_deref().unwrap_or(&artifact.title));
    let step_text = step_label.clone().unwrap_or_default();
    let title = artifact.title.clone();
    let meta = artifact.meta.clone().unwrap_or_default();
    let expanded_attr = if expanded { "true" } else { "false" };
    let dim = dimmed.then_some("true");
    let pending_attr = pending.then_some("true");
    let click_artifact = artifact.clone();

    rsx! {
        li { class: "kit-slr__tile-cell",
            button {
                id: "{trigger}",
                class: "kit-slr__tile",
                r#type: "button",
                "data-kind": kind,
                "data-pending": pending_attr,
                "data-dim": dim,
                "aria-expanded": expanded_attr,
                "aria-label": "{name}",
                onclick: move |_| {
                    on_toggle.call((Open::Artifact(index), Selection::Artifact(click_artifact.clone())));
                },
                span { class: "kit-slr__tile-preview", "aria-hidden": "true",
                    if let Some(src) = image {
                        img { src: src, alt: "" }
                    }
                    if show_placeholder {
                        span { class: "kit-slr__placeholder" }
                    }
                    if show_lines {
                        span { class: "kit-slr__lines",
                            for line in lines {
                                span { class: "kit-slr__line-text", {line} }
                            }
                        }
                    }
                }
                span { class: "kit-slr__tile-foot", "aria-hidden": "true",
                    span { class: "kit-slr__tile-mark",
                        if let Some(src) = mark_source {
                            img { src: src, alt: "" }
                        } else {
                            {mark_text}
                        }
                    }
                    span { class: "kit-slr__tile-title", {title} }
                    if !status.is_empty() {
                        span { class: "kit-slr__tile-status", {status} }
                    }
                }
                span { class: "kit-slr__tile-meta", "aria-hidden": "true",
                    span { class: "kit-slr__tile-step", {step_text} }
                    span { {meta} }
                }
            }
        }
    }
}

#[component]
fn DetailCard(
    root: String,
    target: Open,
    steps: Vec<Step>,
    drawn: Vec<DrawnLoop>,
    artifacts: Vec<Artifact>,
    format_duration: Option<Callback<u64, String>>,
    on_close: Callback<()>,
) -> Element {
    let Some(card) = card_content(target, &steps, &drawn, &artifacts, format_duration) else {
        return rsx! {};
    };
    let heading_id = format!("{root}-card-title");

    rsx! {
        div { class: "kit-slr__scrim", "aria-hidden": "true", onclick: move |_| on_close.call(()) }
        div {
            class: "kit-slr__card",
            role: "dialog",
            "aria-labelledby": "{heading_id}",
            tabindex: "-1",
            onmounted: move |event: MountedEvent| {
                let node = event.data();
                spawn(async move {
                    let _ = node.set_focus(true).await;
                });
            },
            header { class: "kit-slr__card-head",
                p { class: "kit-slr__kicker", {card.kicker.clone()} }
                button {
                    class: "kit-slr__close",
                    r#type: "button",
                    "aria-label": "Close",
                    onclick: move |_| on_close.call(()),
                    "×"
                }
            }
            h4 { id: "{heading_id}", class: "kit-slr__card-title", {card.heading.clone()} }
            if let Some(route) = card.route.clone() {
                p { class: "kit-slr__route", {route} }
            }
            for line in card.body.clone() {
                p { class: "kit-slr__body", {line} }
            }
            if !card.lines.is_empty() {
                ul { class: "kit-slr__card-lines",
                    for line in card.lines.clone() {
                        li { {line} }
                    }
                }
            }
            if let Some(src) = card.image.clone() {
                img { class: "kit-slr__card-img", src: src, alt: "" }
            }
            if !card.tools.is_empty() {
                ul { class: "kit-slr__card-tools",
                    for tool in card.tools.clone() {
                        li { class: "kit-slr__card-tool",
                            span { class: "kit-slr__tool-tile", "aria-hidden": "true",
                                if let Some(src) = tool.logo.clone() {
                                    img { src: src, alt: "" }
                                } else {
                                    {initial_of(&tool.name)}
                                }
                            }
                            span { {tool.name.clone()} }
                        }
                    }
                }
            }
            dl { class: "kit-slr__facts",
                for (label, value) in card.facts.clone() {
                    div { class: "kit-slr__fact",
                        dt { {label} }
                        dd { {value} }
                    }
                }
            }
        }
    }
}
