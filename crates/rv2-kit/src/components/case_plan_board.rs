//! Case plan board: one open case run through a plan of stages. A task starts
//! once every item, task and milestone it waits for is in place, so the board
//! shows what is running, what is waiting and on what.
//!
//! Design choice: the run is a plain state machine (`Run::advance`) stepped by
//! a browser timer, so SSR and tests see the same states a viewer sees.
//! Design choice: `start_at_ms` fast-forwards the first case at mount, so a
//! static gallery shows a mid-run board.
//! Design choice: a dependency shows as a diamond on each card edge and as the
//! waits list on the card, not as a drawn connector line.
//! Design choice: `loop_case` stands in for `loop`, which is a Rust keyword.
//! Design choice: a planned optional task is required for the case to close.
//! Not implemented: connector lines and the light that travels along them
//! (they need layout measurement between stage columns); the soft edge fade on
//! the side with more content to scroll to.
//! Browser checks: the run advances and holds while a card is open; Left,
//! Right, Home and End move between case tabs; Esc returns focus to the card's
//! task; a narrow plan scrolls inside its container; fills, shimmer and the
//! folder animation stop under reduced motion; state badges stay readable in
//! light and dark.

use std::collections::BTreeSet;

use dioxus::prelude::*;

use crate::internal::{KIT_CSS, class_list, focus_after_frame, next_id, sleep};

mod engine;

pub use engine::{
    CaseFile, Item, Milestone, Phase, Rules, Run, RunEvent, Stage, Task, TaskKind, TaskRun,
    is_satisfied, waits_of,
};
use engine::{DEFAULT_DURATION_MS, RunMap, TICK_MS, announcement, start_map};

const CSS: Asset = asset!("/assets/case-plan-board.css");

const PALETTE: [&str; 6] = [
    "var(--kit-id-1)",
    "var(--kit-id-2)",
    "var(--kit-id-3)",
    "var(--kit-id-4)",
    "var(--kit-id-5)",
    "var(--kit-id-6)",
];
const MARKS: [&str; 6] = ["◆", "●", "▲", "■", "✚", "★"];
/// Props the timer reads without subscribing the component to them.
#[derive(Clone, PartialEq, Debug)]
struct Live {
    cases: Vec<CaseFile>,
    rules: Rules,
    now_ms: Option<u64>,
    planned: BTreeSet<String>,
}

fn reset_run(live: Signal<Live>, mut runs: Signal<RunMap>, id: &str) {
    let live = live.peek().clone();
    let Some(case) = live.cases.iter().find(|c| c.case_id == id) else {
        return;
    };
    let planned = runs
        .peek()
        .get(id)
        .map_or_else(|| live.planned.clone(), |r| r.planned.clone());
    let clock = live.now_ms.unwrap_or(0);
    runs.write()
        .insert(id.to_string(), Run::fresh(case, &planned, clock));
}

fn select_case(
    live: Signal<Live>,
    mut active: Signal<String>,
    mut open: Signal<Option<String>>,
    runs: Signal<RunMap>,
    id: &str,
    on_change: Option<EventHandler<String>>,
) {
    if active.peek().as_str() == id {
        return;
    }
    reset_run(live, runs, id);
    active.set(id.to_string());
    open.set(None);
    if let Some(handler) = on_change {
        handler.call(id.to_string());
    }
}

fn with_run(mut runs: Signal<RunMap>, id: &str, change: impl FnOnce(&mut Run)) {
    if let Some(run) = runs.write().get_mut(id) {
        change(run);
    }
}

/// One engine step for the open case. Runs in the browser timer.
fn tick(
    live: Signal<Live>,
    active: Signal<String>,
    open: Signal<Option<String>>,
    mut runs: Signal<RunMap>,
) -> Option<String> {
    let live = live.peek().clone();
    let id = active.peek().clone();
    let case = live.cases.iter().find(|c| c.case_id == id)?;
    let held = open.peek().is_some();
    let mut all = runs.write();
    let run = all.get_mut(&id)?;
    let clock = live.now_ms.unwrap_or(run.elapsed_ms);
    let events = run.advance(case, live.rules, TICK_MS, held, clock);
    announcement(case, &events)
}

fn dom_id(base: &str, kind: &str, id: &str) -> String {
    let slug: String = id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    format!("{base}-{kind}-{slug}")
}

fn toggle_card(
    mut open: Signal<Option<String>>,
    mut by_key: Signal<bool>,
    id: String,
    detail: String,
) {
    let via_key = by_key();
    by_key.set(false);
    let current = open.peek().clone();
    if current.as_deref() == Some(id.as_str()) {
        open.set(None);
        return;
    }
    open.set(Some(id));
    if via_key {
        focus_after_frame(&detail);
    }
}

fn remember_key(mut by_key: Signal<bool>, event: &KeyboardEvent) {
    match event.key() {
        Key::Enter => by_key.set(true),
        Key::Character(c) if c == " " => {
            event.prevent_default();
            by_key.set(true);
        }
        _ => {}
    }
}

fn apply_action(
    runs: Signal<RunMap>,
    active: Signal<String>,
    on_approve: Option<EventHandler<String>>,
    on_plan: Option<EventHandler<String>>,
    id: String,
    action: &str,
) {
    let case_id = active.peek().clone();
    if action == "Approve" {
        with_run(runs, &case_id, |run| run.approve(&id));
        if let Some(handler) = on_approve {
            handler.call(id);
        }
    } else {
        with_run(runs, &case_id, |run| run.plan(&id));
        if let Some(handler) = on_plan {
            handler.call(id);
        }
    }
}

fn stop(event: MouseEvent) {
    event.stop_propagation();
}

fn state_word(phase: Phase) -> &'static str {
    match phase {
        Phase::Dormant => "Not planned",
        Phase::Waiting | Phase::Ready => "Waiting",
        Phase::Starting => "Starting",
        Phase::Working => "Working",
        Phase::Awaiting => "Awaiting approval",
        Phase::Done => "Done",
    }
}

fn phase_class(phase: Phase) -> &'static str {
    match phase {
        Phase::Dormant => "is-dormant",
        Phase::Waiting | Phase::Ready => "is-waiting",
        Phase::Starting => "is-starting",
        Phase::Working => "is-working",
        Phase::Awaiting => "is-awaiting",
        Phase::Done => "is-done",
    }
}

fn phase_glyph(phase: Phase) -> &'static str {
    match phase {
        Phase::Dormant => "+",
        Phase::Waiting | Phase::Ready => "◌",
        Phase::Starting => "◐",
        Phase::Working => "●",
        Phase::Awaiting => "!",
        Phase::Done => "✓",
    }
}

fn diamond_fill(phase: Phase) -> &'static str {
    match phase {
        Phase::Done => "is-filled",
        Phase::Starting | Phase::Working | Phase::Awaiting => "is-started",
        _ => "",
    }
}

fn clock_text(ms: u64) -> String {
    let seconds = ms / 1000;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn timing_text(run: &TaskRun) -> String {
    match (run.started_ms, run.finished_ms) {
        (Some(start), Some(end)) => format!("Took {}", clock_text(end.saturating_sub(start))),
        (Some(start), None) => format!("Started at {}", clock_text(start)),
        (None, _) => "Not started".to_string(),
    }
}

fn initials(name: &str) -> String {
    name.split_whitespace()
        .take(2)
        .filter_map(|word| word.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}

#[derive(Clone, PartialEq, Debug)]
struct TaskView {
    id: String,
    label: String,
    performer: String,
    phase: Phase,
    optional: bool,
    stage: String,
    accent: String,
    mark: String,
    image: Option<String>,
    figure: String,
    pct: u64,
    waits: Vec<(String, bool)>,
    waiting_text: String,
    timing: String,
    action: Option<&'static str>,
    dom: String,
    detail: String,
    open: bool,
}

#[derive(Clone, PartialEq, Debug)]
struct MilestoneView {
    id: String,
    label: String,
    stage: String,
    reached: bool,
    waits: Vec<(String, bool)>,
    timing: String,
    dom: String,
    detail: String,
    open: bool,
}

#[derive(Clone, PartialEq, Debug)]
struct StageView {
    id: String,
    label: String,
    tasks: Vec<TaskView>,
    milestones: Vec<MilestoneView>,
}

fn task_view(
    case: &CaseFile,
    run: &Run,
    task: &Task,
    index: usize,
    stage: &str,
    open: Option<&str>,
    base: &str,
) -> TaskView {
    let tr = run.tasks.get(&task.id).cloned().unwrap_or_default();
    let phase = tr.phase;
    let waits = waits_of(case, run, &task.entry);
    let unmet: Vec<&str> = waits
        .iter()
        .filter(|(_, met)| !met)
        .map(|(label, _)| label.as_str())
        .collect();
    let total = task.duration_ms.unwrap_or(DEFAULT_DURATION_MS).max(1);
    let pct = match phase {
        Phase::Working => (tr.ms.min(total) * 100) / total,
        Phase::Done => 100,
        _ => 0,
    };
    let figure = match phase {
        Phase::Dormant => "Optional".to_string(),
        Phase::Waiting | Phase::Ready if !unmet.is_empty() => format!("{} to go", unmet.len()),
        Phase::Working => format!("{pct}%"),
        Phase::Awaiting => "Needs you".to_string(),
        _ => String::new(),
    };
    let mark = match task.kind {
        TaskKind::Agent => {
            let key = task.agent_id.as_deref().unwrap_or(&task.id);
            let sum: usize = key.bytes().map(usize::from).sum();
            MARKS[sum % MARKS.len()].to_string()
        }
        _ => initials(&task.performer),
    };
    let image = match task.kind {
        TaskKind::Agent => None,
        TaskKind::Person => task.avatar.clone(),
        TaskKind::Tool => task.logo.clone(),
    };
    TaskView {
        id: task.id.clone(),
        label: task.label.clone(),
        performer: task.performer.clone(),
        phase,
        optional: task.optional,
        stage: stage.to_string(),
        accent: task
            .accent
            .clone()
            .unwrap_or_else(|| PALETTE[index % PALETTE.len()].to_string()),
        mark,
        image,
        figure,
        pct,
        waiting_text: if unmet.is_empty() {
            String::new()
        } else {
            format!("Waits for {}", unmet.join(", "))
        },
        waits,
        timing: timing_text(&tr),
        action: match phase {
            Phase::Dormant => Some("Plan task"),
            Phase::Awaiting => Some("Approve"),
            _ => None,
        },
        dom: dom_id(base, "x", &task.id),
        detail: dom_id(base, "d", &task.id),
        open: open == Some(task.id.as_str()),
    }
}

fn milestone_view(
    case: &CaseFile,
    run: &Run,
    milestone: &Milestone,
    stage: &str,
    open: Option<&str>,
    base: &str,
) -> MilestoneView {
    let waits = waits_of(case, run, &milestone.entry);
    let reached = is_satisfied(case, run, &milestone.id);
    let timing = match run.reached.get(&milestone.id) {
        Some(at) => format!("Reached at {}", clock_text(*at)),
        None => {
            let unmet = waits.iter().filter(|(_, met)| !met).count();
            format!("{unmet} still to come")
        }
    };
    MilestoneView {
        id: milestone.id.clone(),
        label: milestone.label.clone(),
        stage: stage.to_string(),
        reached,
        waits,
        timing,
        dom: dom_id(base, "x", &milestone.id),
        detail: dom_id(base, "d", &milestone.id),
        open: open == Some(milestone.id.as_str()),
    }
}

fn build_stages(case: &CaseFile, run: &Run, open: Option<&str>, base: &str) -> Vec<StageView> {
    case.stages
        .iter()
        .map(|stage| {
            let tasks = case
                .tasks
                .iter()
                .enumerate()
                .filter(|(_, t)| t.stage_id == stage.id)
                .map(|(i, t)| task_view(case, run, t, i, &stage.label, open, base))
                .collect();
            let milestones = case
                .milestones
                .iter()
                .filter(|m| m.stage_id == stage.id)
                .map(|m| milestone_view(case, run, m, &stage.label, open, base))
                .collect();
            StageView {
                id: stage.id.clone(),
                label: stage.label.clone(),
                tasks,
                milestones,
            }
        })
        .collect()
}

fn waits_list(waits: &[(String, bool)]) -> Element {
    rsx! {
        ul { class: "kit-case-plan__waits",
            for (wait, met) in waits.iter().cloned() {
                {
                    let cls = if met { "kit-case-plan__wait is-met" } else { "kit-case-plan__wait" };
                    let word = if met { "done" } else { "waiting" };
                    let tick = if met { "✓" } else { "○" };
                    rsx! {
                        li { key: "{wait}", class: cls,
                            span { class: "kit-case-plan__tick", "aria-hidden": "true", "{tick}" }
                            span { class: "kit-case-plan__wait-label", dir: "auto", "{wait}" }
                            span { class: "kit-case-plan__wait-word", "{word}" }
                        }
                    }
                }
            }
        }
    }
}

/// One case run through a plan of stages, with tabs when several cases are given.
#[component]
pub fn CasePlanBoard(
    #[props(default)] cases: Vec<CaseFile>,
    #[props(default)] default_case_id: Option<String>,
    #[props(default)] on_case_change: Option<EventHandler<String>>,
    #[props(default, into)] name: String,
    #[props(default)] detail: Option<String>,
    #[props(default)] accent: Option<String>,
    #[props(default)] stages: Vec<Stage>,
    #[props(default)] items: Vec<Item>,
    #[props(default)] tasks: Vec<Task>,
    #[props(default)] milestones: Vec<Milestone>,
    #[props(default)] planned: Vec<String>,
    #[props(default = true)] auto_approve: bool,
    #[props(default = true)] loop_case: bool,
    #[props(default)] now_ms: Option<u64>,
    #[props(default)] start_at_ms: u64,
    #[props(default)] on_approve: Option<EventHandler<String>>,
    #[props(default)] on_plan: Option<EventHandler<String>>,
    #[props(default, into)] class_name: String,
) -> Element {
    let planned_set: BTreeSet<String> = planned.into_iter().collect();
    let single = CaseFile {
        case_id: "case".into(),
        name,
        detail,
        accent,
        stages,
        items,
        tasks,
        milestones,
    };
    let all: Vec<CaseFile> = if cases.is_empty() {
        vec![single]
    } else {
        cases
    };
    let rules = Rules {
        auto_approve,
        loop_case,
    };
    let first = default_case_id
        .filter(|id| all.iter().any(|c| &c.case_id == id))
        .unwrap_or_else(|| all[0].case_id.clone());

    let uid = use_hook(next_id);
    let base = format!("cpb-{uid}");
    let init_live = Live {
        cases: all.clone(),
        rules,
        now_ms,
        planned: planned_set.clone(),
    };
    let mut live = use_signal(move || init_live);
    let init_runs = {
        let (cases, first, planned) = (all.clone(), first.clone(), planned_set.clone());
        move || start_map(&cases, &first, &planned, rules, now_ms, start_at_ms)
    };
    let runs = use_signal(init_runs);
    let init_active = first.clone();
    let active = use_signal(move || init_active);
    let mut open = use_signal(|| None::<String>);
    let by_key = use_signal(|| false);
    let mut announce = use_signal(String::new);

    use_effect(use_reactive(
        (&all, &rules, &now_ms, &planned_set),
        move |(cases, rules, now_ms, planned)| {
            live.set(Live {
                cases,
                rules,
                now_ms,
                planned,
            });
        },
    ));

    use_hook(move || {
        if cfg!(target_arch = "wasm32") {
            spawn(async move {
                loop {
                    sleep(TICK_MS as u32).await;
                    if let Some(text) = tick(live, active, open, runs) {
                        announce.set(text);
                    }
                }
            });
        }
    });

    let active_id = active();
    let case = all
        .iter()
        .find(|c| c.case_id == active_id)
        .cloned()
        .unwrap_or_else(|| all[0].clone());
    let run = runs()
        .get(&case.case_id)
        .cloned()
        .unwrap_or_else(|| Run::fresh(&case, &planned_set, now_ms.unwrap_or(0)));
    let open_id = open();
    let paused = run.paused.to_string();
    let pause_label = if run.paused { "Resume" } else { "Pause" };
    let status = if run.closed {
        "Closed"
    } else if run.paused || open_id.is_some() {
        "Holding"
    } else {
        "Running"
    };
    let stage_views = build_stages(&case, &run, open_id.as_deref(), &base);
    let tab_ids: Vec<String> = all.iter().map(|c| c.case_id.clone()).collect();
    let case_index = tab_ids
        .iter()
        .position(|id| *id == case.case_id)
        .unwrap_or(0);
    let case_accent = case
        .accent
        .clone()
        .unwrap_or_else(|| PALETTE[case_index % PALETTE.len()].to_string());
    let tab_panel_label = if tab_ids.len() > 1 {
        Some(dom_id(&base, "tab", &case.case_id))
    } else {
        None
    };
    let root_cls = class_list("kit-case-plan", &class_name);
    let announced = announce();
    let doc_count = format!("{} documents", case.items.len());
    let case_key = case.case_id.clone();
    let root_base = base.clone();
    let panel_id = format!("{base}-panel");

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            class: root_cls,
            onmousedown: move |_| {
                let is_open = open.peek().is_some();
                if is_open {
                    open.set(None);
                }
            },
            onkeydown: move |event: KeyboardEvent| {
                if !matches!(event.key(), Key::Escape) {
                    return;
                }
                let current = open.peek().clone();
                if let Some(id) = current {
                    open.set(None);
                    focus_after_frame(&dom_id(&root_base, "x", &id));
                }
            },
            if tab_ids.len() > 1 {
                div { class: "kit-case-plan__tabs", role: "tablist", "aria-label": "Cases",
                    for (index, tab) in all.iter().cloned().enumerate() {
                        {
                            let selected = tab.case_id == case.case_id;
                            let tab_dom = dom_id(&base, "tab", &tab.case_id);
                            let tab_class = if selected { "kit-case-plan__tab is-open" } else { "kit-case-plan__tab" };
                            let tab_index = if selected { "0" } else { "-1" };
                            let tab_selected = if selected { "true" } else { "false" };
                            let tab_aria = format!(
                                "{}, {}",
                                tab.name,
                                if selected { "open" } else { "not open" }
                            );
                            let tab_accent = tab
                                .accent
                                .clone()
                                .unwrap_or_else(|| PALETTE[index % PALETTE.len()].to_string());
                            let tab_style = format!("--cpb-accent: {tab_accent}");
                            let tab_title = tab.detail.clone().unwrap_or_default();
                            let tab_name = tab.name.clone();
                            let tab_id = tab.case_id.clone();
                            let click_id = tab.case_id.clone();
                            let ring = tab_ids.clone();
                            let ring_base = base.clone();
                            let ring_current = case.case_id.clone();
                            rsx! {
                                button {
                                    key: "{tab_id}",
                                    r#type: "button",
                                    role: "tab",
                                    id: "{tab_dom}",
                                    class: tab_class,
                                    style: "{tab_style}",
                                    title: "{tab_title}",
                                    "aria-label": "{tab_aria}",
                                    "aria-selected": "{tab_selected}",
                                    "aria-controls": "{panel_id}",
                                    tabindex: "{tab_index}",
                                    onmousedown: stop,
                                    onclick: move |_| {
                                        select_case(live, active, open, runs, &click_id, on_case_change);
                                    },
                                    onkeydown: move |event: KeyboardEvent| {
                                        let len = ring.len();
                                        let at = ring.iter().position(|id| *id == ring_current).unwrap_or(0);
                                        let next = match event.key() {
                                            Key::ArrowRight => (at + 1) % len,
                                            Key::ArrowLeft => (at + len - 1) % len,
                                            Key::Home => 0,
                                            Key::End => len - 1,
                                            _ => return,
                                        };
                                        event.prevent_default();
                                        let target = ring[next].clone();
                                        select_case(live, active, open, runs, &target, on_case_change);
                                        focus_after_frame(&dom_id(&ring_base, "tab", &target));
                                    },
                                    span { class: "kit-case-plan__folder", "aria-hidden": "true" }
                                    span { class: "kit-case-plan__tab-name", dir: "auto", "{tab_name}" }
                                }
                            }
                        }
                    }
                }
            }
            div {
                key: "{case_key}",
                class: "kit-case-plan__case",
                role: "tabpanel",
                id: "{panel_id}",
                "aria-labelledby": tab_panel_label,
                style: "--cpb-accent: {case_accent}",
                header { class: "kit-case-plan__bar",
                    div { class: "kit-case-plan__docs",
                        span { class: "kit-case-plan__count", "{doc_count}" }
                        for item in case.items.iter().cloned() {
                            span { key: "{item.id}", class: "kit-case-plan__chip", title: "{item.label}",
                                span { class: "kit-case-plan__chip-icon", "aria-hidden": "true" }
                                span { class: "kit-case-plan__chip-label", dir: "auto", "{item.label}" }
                            }
                        }
                    }
                    div { class: "kit-case-plan__toolbar",
                        span { class: "kit-case-plan__status", "{status}" }
                        button {
                            r#type: "button",
                            class: "kit-case-plan__btn",
                            "aria-pressed": "{paused}",
                            onclick: move |_| {
                                let id = active.peek().clone();
                                with_run(runs, &id, |r| r.paused = !r.paused);
                            },
                            "{pause_label}"
                        }
                        button {
                            r#type: "button",
                            class: "kit-case-plan__btn",
                            onclick: move |_| {
                                let id = active.peek().clone();
                                reset_run(live, runs, &id);
                                open.set(None);
                            },
                            "Restart"
                        }
                    }
                }
                ul { class: "kit-case-plan__file", "aria-label": "Case file",
                    for item in case.items.iter().cloned() {
                        {
                            let arrived = run.arrived.contains(&item.id);
                            let cls = if arrived { "kit-case-plan__doc is-in" } else { "kit-case-plan__doc is-pending" };
                            let word = if arrived { "arrived" } else { "pending" };
                            let mark = if arrived { "✓" } else { "◷" };
                            rsx! {
                                li { key: "{item.id}", class: cls,
                                    span { class: "kit-case-plan__doc-mark", "aria-hidden": "true", "{mark}" }
                                    span { class: "kit-case-plan__doc-label", dir: "auto", "{item.label}" }
                                    span { class: "kit-case-plan__doc-state", "{word}" }
                                }
                            }
                        }
                    }
                }
                div {
                    class: "kit-case-plan__plan",
                    onscroll: move |_| {
                        let is_open = open.peek().is_some();
                        if is_open {
                            open.set(None);
                        }
                    },
                    div { class: "kit-case-plan__stages",
                        for stage in stage_views.iter().cloned() {
                            section { key: "{stage.id}", class: "kit-case-plan__stage", "aria-label": "{stage.label}",
                                h3 { class: "kit-case-plan__stage-label", dir: "auto", "{stage.label}" }
                                div { class: "kit-case-plan__panel",
                                    for task in stage.tasks.iter().cloned() {
                                        {
                                            let cls = format!(
                                                "kit-case-plan__task {}{}",
                                                phase_class(task.phase),
                                                if task.optional { " is-optional" } else { "" }
                                            );
                                            let aria = format!(
                                                "{}, {}, {}{}",
                                                task.label,
                                                task.performer,
                                                state_word(task.phase),
                                                if task.optional { ", optional" } else { "" }
                                            );
                                            let expanded = if task.open { "true" } else { "false" };
                                            let controls = if task.open { Some(task.detail.clone()) } else { None };
                                            let style = format!("--cpb-accent: {}", task.accent);
                                            let dia_in = format!("kit-case-plan__dia kit-case-plan__dia--in {}", diamond_fill(task.phase));
                                            let dia_out = format!("kit-case-plan__dia kit-case-plan__dia--out {}", diamond_fill(task.phase));
                                            let width = format!("width: {}%", task.pct);
                                            let glyph = phase_glyph(task.phase);
                                            let word = state_word(task.phase);
                                            let figure = task.figure.clone();
                                            let timing = task.timing.clone();
                                            let stage_name = task.stage.clone();
                                            let label = task.label.clone();
                                            let performer = task.performer.clone();
                                            let mark = task.mark.clone();
                                            let image = task.image.clone();
                                            let waiting_text = task.waiting_text.clone();
                                            let dom = task.dom.clone();
                                            let detail_id = task.detail.clone();
                                            let task_id = task.id.clone();
                                            let card_id = task.id.clone();
                                            let card_detail = task.detail.clone();
                                            let card_action = task.action.filter(|_| !task.open);
                                            let detail_action = task.action;
                                            let detail_title = format!("{} details", task.label);
                                            let is_waiting = matches!(task.phase, Phase::Waiting | Phase::Ready | Phase::Dormant);
                                            let trigger_action_id = task_id.clone();
                                            let detail_action_id = task_id.clone();
                                            rsx! {
                                                div { key: "{task_id}", class: cls, style: "{style}",
                                                    span { class: dia_in, "aria-hidden": "true" }
                                                    button {
                                                        r#type: "button",
                                                        id: "{dom}",
                                                        class: "kit-case-plan__trigger",
                                                        "aria-label": "{aria}",
                                                        "aria-expanded": "{expanded}",
                                                        "aria-controls": controls,
                                                        onmousedown: stop,
                                                        onkeydown: move |event: KeyboardEvent| remember_key(by_key, &event),
                                                        onclick: move |_| toggle_card(open, by_key, card_id.clone(), card_detail.clone()),
                                                        span { class: "kit-case-plan__mark", "aria-hidden": "true",
                                                            if let Some(src) = image.clone() {
                                                                img { src: "{src}", alt: "" }
                                                            } else {
                                                                "{mark}"
                                                            }
                                                        }
                                                        span { class: "kit-case-plan__body",
                                                            span { class: "kit-case-plan__label", dir: "auto", "{label}" }
                                                            span { class: "kit-case-plan__who", dir: "auto", "{performer}" }
                                                            if !waiting_text.is_empty() {
                                                                span { class: "kit-case-plan__waiting", "{waiting_text}" }
                                                            }
                                                        }
                                                        span { class: "kit-case-plan__side",
                                                            span { class: "kit-case-plan__badge",
                                                                span { "aria-hidden": "true", "{glyph} " }
                                                                "{word}"
                                                            }
                                                            if !figure.is_empty() {
                                                                span { class: "kit-case-plan__figure", "{figure}" }
                                                            }
                                                        }
                                                        if task.phase == Phase::Working {
                                                            span { class: "kit-case-plan__bar-track", "aria-hidden": "true",
                                                                span { class: "kit-case-plan__bar-fill", style: "{width}" }
                                                            }
                                                        }
                                                        if task.phase == Phase::Starting {
                                                            span { class: "kit-case-plan__sweep", "aria-hidden": "true" }
                                                        }
                                                    }
                                                    span { class: dia_out, "aria-hidden": "true" }
                                                    if let Some(act) = card_action {
                                                        button {
                                                            r#type: "button",
                                                            class: "kit-case-plan__action",
                                                            onmousedown: stop,
                                                            onclick: move |_| apply_action(runs, active, on_approve, on_plan, trigger_action_id.clone(), act),
                                                            "{act}"
                                                        }
                                                    }
                                                    if is_waiting && !task.open {
                                                        div { class: "kit-case-plan__hover", {waits_list(&task.waits)} }
                                                    }
                                                    if task.open {
                                                        div {
                                                            id: "{detail_id}",
                                                            class: "kit-case-plan__detail",
                                                            role: "region",
                                                            "aria-label": "{detail_title}",
                                                            tabindex: "-1",
                                                            onmousedown: stop,
                                                            dl { class: "kit-case-plan__facts",
                                                                dt { "Stage" }
                                                                dd { dir: "auto", "{stage_name}" }
                                                                dt { "Timing" }
                                                                dd { "{timing}" }
                                                            }
                                                            p { class: "kit-case-plan__waits-title", "Waits for" }
                                                            {waits_list(&task.waits)}
                                                            if let Some(act) = detail_action {
                                                                button {
                                                                    r#type: "button",
                                                                    class: "kit-case-plan__action",
                                                                    onclick: move |_| apply_action(runs, active, on_approve, on_plan, detail_action_id.clone(), act),
                                                                    "{act}"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    for milestone in stage.milestones.iter().cloned() {
                                        {
                                            let cls = if milestone.reached { "kit-case-plan__milestone is-reached" } else { "kit-case-plan__milestone is-open" };
                                            let state = if milestone.reached { "Reached" } else { "Open" };
                                            let aria = format!("{}, {}", milestone.label, state.to_lowercase());
                                            let check = if milestone.reached { "✓" } else { "" };
                                            let expanded = if milestone.open { "true" } else { "false" };
                                            let controls = if milestone.open { Some(milestone.detail.clone()) } else { None };
                                            let dom = milestone.dom.clone();
                                            let label = milestone.label.clone();
                                            let stage_name = milestone.stage.clone();
                                            let timing = milestone.timing.clone();
                                            let detail_id = milestone.detail.clone();
                                            let detail_title = format!("{} details", milestone.label);
                                            let click_id = milestone.id.clone();
                                            let click_detail = milestone.detail.clone();
                                            rsx! {
                                                div { key: "{click_id}", class: cls,
                                                    button {
                                                        r#type: "button",
                                                        id: "{dom}",
                                                        class: "kit-case-plan__pill",
                                                        "aria-label": "{aria}",
                                                        "aria-expanded": "{expanded}",
                                                        "aria-controls": controls,
                                                        onmousedown: stop,
                                                        onkeydown: move |event: KeyboardEvent| remember_key(by_key, &event),
                                                        onclick: move |_| toggle_card(open, by_key, click_id.clone(), click_detail.clone()),
                                                        span { class: "kit-case-plan__check", "aria-hidden": "true", "{check}" }
                                                        span { class: "kit-case-plan__pill-label", dir: "auto", "{label}" }
                                                        span { class: "kit-case-plan__badge", "{state}" }
                                                    }
                                                    if milestone.open {
                                                        div {
                                                            id: "{detail_id}",
                                                            class: "kit-case-plan__detail",
                                                            role: "region",
                                                            "aria-label": "{detail_title}",
                                                            tabindex: "-1",
                                                            onmousedown: stop,
                                                            dl { class: "kit-case-plan__facts",
                                                                dt { "Stage" }
                                                                dd { dir: "auto", "{stage_name}" }
                                                                dt { "Timing" }
                                                                dd { "{timing}" }
                                                            }
                                                            p { class: "kit-case-plan__waits-title", "Waits for" }
                                                            {waits_list(&milestone.waits)}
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
            }
            div { class: "kit-case-plan__sr", role: "status", "aria-live": "polite", "{announced}" }
        }
    }
}
