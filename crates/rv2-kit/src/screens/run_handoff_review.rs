//! Run handoff review: the detail page for one run in which people, agents and
//! tools pass work along. A swimlane diagram (one lane per participant, tasks in
//! execution order, a connector from each task to the task it hands to) sits above
//! a dated list of hand-offs, newest first. A draggable divider sets the split. A
//! hand-off waiting on a person carries Approve and Reject in the list, and the same
//! decision is offered on the task's card.
//!
//! Design choice: a task's shown state comes from the step on screen (done, active,
//! waiting), so a pinned step and a played step share one rule. `Task::state` decides
//! only failure, which a step cannot express.
//! Design choice: hand-off rows are derived from `hands_to` edges that cross lanes. A
//! row exists once its source task has started, so future hand-offs are absent
//! rather than listed as pending.
//! Design choice: lane 0 is the run's owner. The opening hand-off from the owner
//! (`request`) is a row too; the data table has no field for it, so it is an optional
//! prop.
//! Design choice: the diagram is laid out in fixed canvas units inside an
//! aspect-ratio box, so it scales down to its card at phone width instead of
//! scrolling sideways.
//! Design choice: the divider is a focusable separator. A pointer drag measures the
//! region once when it starts, and the drag ends at the component's edge.
//! Not implemented: pointer capture outside the component. Existing rows do not
//! slide when a hand-off is added; the new row appears in place.
//! Browser checks: the sample run plays and holds at the approval with Needs you on
//! the top row; Approve moves that row to handed over and the run continues; Reject
//! halts the steps after it; Stop run reads stopped; Esc closes a task card and
//! returns focus to the task; divider arrows move 2% and Shift+arrows 10%, Home and
//! End reach 20% and 80%, a double-click restores 56%; at 390 px the State column is
//! hidden and the page does not scroll sideways; reduced motion stops the live mark.

use std::rc::Rc;

use dioxus::prelude::*;

use crate::internal::{KIT_CSS, copy_to_clipboard, focus_after_frame, focus_id, next_id, sleep};

const CSS: Asset = asset!("/assets/run-handoff-review.css");

/// The lane that owns the run; its hand-off is the request.
const OWNER: usize = 0;
const LABEL_W: f64 = 168.0;
const COL_W: f64 = 124.0;
const LANE_H: f64 = 68.0;
const PAD: f64 = 8.0;
const DEFAULT_SPLIT: f64 = 0.56;
const SPLIT_MIN: f64 = 0.2;
const SPLIT_MAX: f64 = 0.8;
const SPLIT_STEP: f64 = 0.02;
const SPLIT_STEP_LARGE: f64 = 0.1;
const PLAY_MS: u32 = 900;

const SIDEBAR_ITEMS: [&str; 4] = ["Runs", "Approvals", "Agents", "Settings"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneKind {
    Person,
    Agent,
    Tool,
}

impl LaneKind {
    fn key(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::Agent => "agent",
            Self::Tool => "tool",
        }
    }
}

/// One participant. `mark` is a glyph; the kind is also written out in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lane {
    pub name: String,
    pub role: String,
    pub kind: LaneKind,
    pub mark: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskState {
    Pending,
    Running,
    Done,
    Failed,
    WaitingApproval,
    /// Set by a decision only; the run does not continue past it.
    Rejected,
}

impl TaskState {
    fn key(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::WaitingApproval => "waiting",
            Self::Rejected => "rejected",
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::WaitingApproval => "waiting for you",
            Self::Rejected => "rejected",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub id: String,
    pub name: String,
    /// Index into `lanes`.
    pub lane: usize,
    pub state: TaskState,
    /// What the next lane receives, in plain words.
    pub output: String,
    /// Epoch milliseconds.
    pub started_at: u64,
    /// The task is an approval: its lane's person decides it.
    pub needs_approval: bool,
    /// Ids of the tasks this one passes work to.
    pub hands_to: Vec<String>,
}

/// One step of the run: the task ids that are done, active, and (optionally) the
/// approval the step holds at.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct RunStep {
    pub done: Vec<String>,
    pub active: Vec<String>,
    pub waiting: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandoffState {
    InProgress,
    HandedOver,
    Failed,
    WaitingForYou,
    Approved,
    Rejected,
}

impl HandoffState {
    fn key(self) -> &'static str {
        match self {
            Self::InProgress => "in-progress",
            Self::HandedOver => "handed-over",
            Self::Failed => "failed",
            Self::WaitingForYou => "waiting",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::InProgress => "in progress",
            Self::HandedOver | Self::Approved => "handed over",
            Self::Failed => "failed",
            Self::WaitingForYou => "waiting for you",
            Self::Rejected => "rejected",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunStatus {
    NotStarted,
    Running,
    Waiting,
    Shipped,
    Stopped,
    Rejected,
}

impl RunStatus {
    pub fn word(self) -> &'static str {
        match self {
            Self::NotStarted => "not started",
            Self::Running => "running",
            Self::Waiting => "waiting for you",
            Self::Shipped => "shipped",
            Self::Stopped => "stopped",
            Self::Rejected => "rejected",
        }
    }
}

/// A derived hand-off. `from_task` is `None` for the owner's request; `to_task`
/// indexes the task the work is handed to, the one a decision is made on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Handoff {
    pub key: String,
    pub from: usize,
    pub to: usize,
    pub what: String,
    pub state: HandoffState,
    pub at: u64,
    /// The newest row into a pending approval: carries Needs you, Approve and Reject.
    pub flagged: bool,
    pub from_task: Option<usize>,
    pub to_task: Option<usize>,
}

/// The task state shown for `task` at step `index`. With no steps, the task's own state.
pub fn task_state(
    task: &Task,
    steps: &[RunStep],
    index: usize,
    decisions: &[(String, bool)],
) -> TaskState {
    if let Some((_, approved)) = decisions.iter().find(|(id, _)| *id == task.id) {
        return if *approved {
            TaskState::Done
        } else {
            TaskState::Rejected
        };
    }
    let Some(step) = steps.get(index) else {
        return task.state;
    };
    if step.waiting.as_deref() == Some(task.id.as_str()) {
        return TaskState::WaitingApproval;
    }
    if step.active.contains(&task.id) {
        return TaskState::Running;
    }
    if step.done.contains(&task.id) {
        return if task.state == TaskState::Failed {
            TaskState::Failed
        } else {
            TaskState::Done
        };
    }
    TaskState::Pending
}

/// True while the step at `index` waits on an approval nobody has decided.
pub fn held(steps: &[RunStep], index: usize, decisions: &[(String, bool)]) -> bool {
    steps
        .get(index)
        .and_then(|step| step.waiting.as_ref())
        .is_some_and(|id| !decisions.iter().any(|(decided, _)| decided == id))
}

/// The step on screen: the pinned one, else the played one, clamped to the run.
pub fn current_index(len: usize, pinned: Option<usize>, cursor: usize) -> usize {
    pinned.unwrap_or(cursor).min(len.saturating_sub(1))
}

pub fn run_status(
    steps: &[RunStep],
    index: usize,
    decisions: &[(String, bool)],
    stopped: bool,
) -> RunStatus {
    if stopped {
        return RunStatus::Stopped;
    }
    if steps.is_empty() {
        return RunStatus::NotStarted;
    }
    if decisions.iter().any(|(_, approved)| !*approved) {
        return RunStatus::Rejected;
    }
    if held(steps, index, decisions) {
        return RunStatus::Waiting;
    }
    if index + 1 == steps.len() && steps[index].active.is_empty() {
        return RunStatus::Shipped;
    }
    RunStatus::Running
}

/// The hand-off rows for the current task states, newest first. A row is built
/// for each edge that crosses lanes whose source has started. Rows into a pending
/// approval are waiting for you; the newest of them is flagged.
pub fn handoffs(
    tasks: &[Task],
    states: &[TaskState],
    decisions: &[(String, bool)],
    request: Option<&str>,
) -> Vec<Handoff> {
    let mut rows = Vec::new();
    if let (Some(text), Some(first)) = (request, tasks.first()) {
        let started = states.first().is_some_and(|s| *s != TaskState::Pending);
        if started && first.lane != OWNER {
            rows.push(Handoff {
                key: "request".to_string(),
                from: OWNER,
                to: first.lane,
                what: text.to_string(),
                state: HandoffState::HandedOver,
                at: first.started_at.saturating_sub(60_000),
                flagged: false,
                from_task: None,
                to_task: Some(0),
            });
        }
    }
    for (i, task) in tasks.iter().enumerate() {
        if states[i] == TaskState::Pending {
            continue;
        }
        for successor in &task.hands_to {
            let Some(j) = tasks.iter().position(|t| t.id == *successor) else {
                continue;
            };
            let to = &tasks[j];
            if to.lane == task.lane {
                continue;
            }
            // An approval's outcome is handed on only once the next task has started.
            if task.needs_approval && states[j] == TaskState::Pending {
                continue;
            }
            let decision = decisions
                .iter()
                .find(|(id, _)| *id == to.id)
                .map(|(_, approved)| *approved);
            let state = match (decision, states[i]) {
                (Some(true), _) => HandoffState::Approved,
                (Some(false), _) => HandoffState::Rejected,
                (None, TaskState::Running) => HandoffState::InProgress,
                (None, TaskState::Done) if states[j] == TaskState::WaitingApproval => {
                    HandoffState::WaitingForYou
                }
                (None, TaskState::Done) => HandoffState::HandedOver,
                (None, TaskState::Failed) => HandoffState::Failed,
                (None, TaskState::WaitingApproval) => HandoffState::WaitingForYou,
                (None, _) => continue,
            };
            rows.push(Handoff {
                key: format!("{}>{}", task.id, to.id),
                from: task.lane,
                to: to.lane,
                what: task.output.clone(),
                state,
                at: task.started_at,
                flagged: false,
                from_task: Some(i),
                to_task: Some(j),
            });
        }
    }
    rows.sort_by_key(|row| std::cmp::Reverse(row.at));
    if let Some(row) = rows.iter_mut().find(|row| {
        row.state == HandoffState::WaitingForYou
            && row
                .to_task
                .is_some_and(|j| states[j] == TaskState::WaitingApproval)
    }) {
        row.flagged = true;
    }
    rows
}

/// Connectors as (from index, to index, solid). A connector is solid once its
/// source has finished; before that the hand-off is still in the future.
pub fn connectors(tasks: &[Task], states: &[TaskState]) -> Vec<(usize, usize, bool)> {
    let mut edges = Vec::new();
    for (i, task) in tasks.iter().enumerate() {
        for successor in &task.hands_to {
            if let Some(j) = tasks.iter().position(|t| t.id == *successor) {
                let solid = matches!(states[i], TaskState::Done | TaskState::Failed);
                edges.push((i, j, solid));
            }
        }
    }
    edges
}

/// Canvas size in units: the label column plus one column per task, one band per lane.
pub fn canvas(lanes: usize, columns: usize) -> (f64, f64) {
    (LABEL_W + columns as f64 * COL_W, lanes as f64 * LANE_H)
}

/// Left, top, width and height of a task card in canvas units. A task sits in its
/// lane at the column of its position in the run.
pub fn card_box(lane: usize, column: usize) -> (f64, f64, f64, f64) {
    (
        LABEL_W + column as f64 * COL_W + PAD,
        lane as f64 * LANE_H + PAD,
        COL_W - 2.0 * PAD,
        LANE_H - 2.0 * PAD,
    )
}

/// A cubic curve from the right edge of one card to the left edge of the next.
pub fn connector_path(from: (usize, usize), to: (usize, usize)) -> String {
    let (fx, fy, fw, fh) = card_box(from.0, from.1);
    let (tx, ty, _, th) = card_box(to.0, to.1);
    let (x1, y1) = (fx + fw, fy + fh / 2.0);
    let (x2, y2) = (tx, ty + th / 2.0);
    let mid = (x1 + x2) / 2.0;
    format!("M {x1:.1} {y1:.1} C {mid:.1} {y1:.1} {mid:.1} {y2:.1} {x2:.1} {y2:.1}")
}

pub fn clamp_split(value: f64) -> f64 {
    value.clamp(SPLIT_MIN, SPLIT_MAX)
}

/// `HH:MM` in UTC for an epoch-millisecond time.
pub fn clock(ms: u64) -> String {
    format!("{:02}:{:02}", (ms / 3_600_000) % 24, (ms / 60_000) % 60)
}

fn lane_name(lanes: &[Lane], index: usize) -> String {
    lanes
        .get(index)
        .map_or_else(String::new, |lane| lane.name.clone())
}

fn pct(value: f64, total: f64) -> f64 {
    value / total * 100.0
}

/// The run as swimlanes above a list of hand-offs, with a divider between them.
///
/// `steps` plays the run on its own unless `step` pins it to one index. A step
/// listing an approval as `waiting` holds until `on_approve` or `on_reject` is
/// answered in this view.
#[component]
pub fn RunHandoffReview(
    #[props(into)] title: String,
    #[props(into)] run_number: String,
    lanes: Vec<Lane>,
    tasks: Vec<Task>,
    /// The owner's opening hand-off, shown as the first row.
    #[props(default)]
    request: Option<String>,
    #[props(default)] step: Option<usize>,
    #[props(default)] steps: Vec<RunStep>,
    #[props(default)] on_approve: Option<EventHandler<Task>>,
    #[props(default)] on_reject: Option<EventHandler<Task>>,
    #[props(default)] on_stop: Option<EventHandler<()>>,
    #[props(default)] loading: bool,
    #[props(default)] empty: bool,
    #[props(default = "Workspace".to_string(), into)] workspace: String,
    #[props(default)] on_navigate: Option<EventHandler<String>>,
) -> Element {
    let uid = use_hook(next_id);
    let mut cursor = use_signal(|| 0_usize);
    let mut decisions = use_signal(Vec::<(String, bool)>::new);
    let mut stopped = use_signal(|| false);
    let mut split = use_signal(|| DEFAULT_SPLIT);
    // (pointer y at start, split at start, region height in px once measured)
    let mut drag = use_signal(|| None::<(f64, f64, f64)>);
    let mut open_rows = use_signal(Vec::<String>::new);
    let mut card = use_signal(|| None::<usize>);
    let mut menu = use_signal(|| false);
    let mut region = use_signal(|| None::<Rc<MountedData>>);
    let mut focused_row = use_signal(|| 0_usize);
    let mut live_steps = use_signal(Vec::<RunStep>::new);
    let mut playing = use_signal(|| false);

    if *live_steps.peek() != steps {
        live_steps.set(steps.clone());
    }
    let wants_play = step.is_none() && !empty && !loading && !steps.is_empty();
    if *playing.peek() != wants_play {
        playing.set(wants_play);
    }

    // The sample run advances one step at a time and holds at a waiting step, or
    // at a rejection. It never runs past the last step the host supplied.
    use_future(move || async move {
        loop {
            sleep(PLAY_MS).await;
            if !*playing.peek() || *stopped.peek() {
                continue;
            }
            let at = *cursor.peek();
            let run = live_steps.peek().clone();
            let decided = decisions.peek().clone();
            if at + 1 >= run.len()
                || held(&run, at, &decided)
                || decided.iter().any(|(_, approved)| !*approved)
            {
                continue;
            }
            cursor.set(at + 1);
        }
    });

    let index = current_index(steps.len(), step, cursor());
    let decided = decisions();
    let status = if empty {
        RunStatus::NotStarted
    } else {
        run_status(&steps, index, &decided, stopped())
    };
    let states: Vec<TaskState> = if empty {
        vec![TaskState::Pending; tasks.len()]
    } else {
        tasks
            .iter()
            .map(|task| task_state(task, &steps, index, &decided))
            .collect()
    };
    let rows = if empty {
        Vec::new()
    } else {
        handoffs(&tasks, &states, &decided, request.as_deref())
    };
    let edges = connectors(&tasks, &states);
    let (cw, ch) = canvas(lanes.len(), tasks.len().max(1));
    let split_pct = split() * 100.0;
    let live_run = matches!(status, RunStatus::Running | RunStatus::Waiting);
    let announce = match status {
        RunStatus::Waiting | RunStatus::Shipped | RunStatus::Stopped | RunStatus::Rejected => {
            status.word()
        }
        _ => "",
    };
    let status_k = status_key(status);
    let status_word = status.word();
    let row_count = rows.len();
    let open_card = card().filter(|ti| *ti < tasks.len());

    let mut decide = move |task: Task, approved: bool| {
        decisions.with_mut(|list| list.push((task.id.clone(), approved)));
        let handler = if approved { on_approve } else { on_reject };
        if let Some(handler) = handler {
            handler.call(task);
        }
    };
    let stop = move |_: MouseEvent| {
        stopped.set(true);
        if let Some(handler) = on_stop {
            handler.call(());
        }
    };
    let title_text = if loading {
        String::new()
    } else {
        title.clone()
    };

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        div {
            class: "kit-rhr",
            "data-loading": loading.then_some("true"),
            "aria-busy": loading.then_some("true"),
            onpointermove: move |event: PointerEvent| {
                if let Some((start_y, start_split, height)) = drag() {
                    if height > 0.0 {
                        let dy = event.client_coordinates().y - start_y;
                        split.set(clamp_split(start_split + dy / height));
                    }
                }
            },
            onpointerup: move |_| drag.set(None),
            onpointerleave: move |_| drag.set(None),
            onkeydown: move |event: KeyboardEvent| {
                if let Key::Escape = event.key() {
                    if let Some(ti) = card() {
                        card.set(None);
                        focus_after_frame(&format!("kit-rhr-{uid}-t{ti}"));
                    }
                    menu.set(false);
                }
            },
            div { class: "kit-rhr__shell",
                nav { class: "kit-rhr__side", "aria-label": "Workspace",
                    p { class: "kit-rhr__ws", "{workspace}" }
                    ul { class: "kit-rhr__nav",
                        for label in SIDEBAR_ITEMS {
                            li { key: "{label}",
                                button {
                                    r#type: "button",
                                    class: "kit-rhr__navbtn",
                                    "aria-current": (label == "Runs").then_some("page"),
                                    onclick: move |_| {
                                        if let Some(handler) = on_navigate {
                                            handler.call(label.to_string());
                                        }
                                    },
                                    "{label}"
                                }
                            }
                        }
                    }
                }
                main { class: "kit-rhr__main",
                    header { class: "kit-rhr__head",
                        div { class: "kit-rhr__titles",
                            nav { class: "kit-rhr__crumbs", "aria-label": "Breadcrumb",
                                span { "Runs" }
                                span { "aria-hidden": "true", "/" }
                                span { "{run_number}" }
                            }
                            if loading {
                                div { class: "kit-rhr__ph kit-rhr__ph--title", "aria-hidden": "true" }
                            } else {
                                h2 { class: "kit-rhr__title", "{title_text}" }
                            }
                        }
                        div { class: "kit-rhr__actions",
                            span { class: "kit-sr", "data-state": "{status_k}", role: "status",
                                "{announce}"
                            }
                            span { class: "kit-rhr__state-word", "{status_word}" }
                            button {
                                r#type: "button",
                                class: "kit-rhr__danger",
                                disabled: !live_run,
                                onclick: stop,
                                "Stop run"
                            }
                            div { class: "kit-rhr__menu",
                                button {
                                    r#type: "button",
                                    class: "kit-rhr__ghost",
                                    "aria-label": "More actions",
                                    "aria-haspopup": "menu",
                                    "aria-expanded": if menu() { "true" } else { "false" },
                                    onclick: move |_| menu.set(!menu()),
                                    "..."
                                }
                                if menu() {
                                    ul { class: "kit-rhr__menu-list", role: "menu",
                                        li { role: "none",
                                            button {
                                                r#type: "button",
                                                role: "menuitem",
                                                class: "kit-rhr__menu-item",
                                                onclick: move |_| {
                                                    copy_to_clipboard(&run_number);
                                                    menu.set(false);
                                                },
                                                "Copy run number"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "kit-rhr__body", style: "--kit-rhr-split: {split_pct:.2}%;",
                        onmounted: move |event: Event<MountedData>| region.set(Some(event.data())),
                        section { class: "kit-rhr__diagram", "aria-label": "Swimlane diagram",
                            if loading {
                                div { class: "kit-rhr__ph kit-rhr__ph--lanes", "aria-hidden": "true" }
                            } else if empty || tasks.is_empty() {
                                p { class: "kit-rhr__note", "This run has not started." }
                            } else {
                                div { class: "kit-rhr__canvas", style: "aspect-ratio: {cw} / {ch};",
                                    for (li, lane) in lanes.iter().enumerate() {
                                        {
                                            let band = format!(
                                                "top: {:.3}%; height: {:.3}%;",
                                                pct(li as f64 * LANE_H, ch),
                                                pct(LANE_H, ch)
                                            );
                                            let who = format!("width: {:.3}%;", pct(LABEL_W, cw));
                                            let kind = lane.kind.key();
                                            let mark = lane.mark.clone();
                                            let name = lane.name.clone();
                                            let role = format!("{}, {kind}", lane.role);
                                            rsx! {
                                                div { key: "lane-{li}", class: "kit-rhr__lane", "data-kind": "{kind}", style: "{band}",
                                                    div { class: "kit-rhr__who", style: "{who}",
                                                        span { class: "kit-rhr__mark", "aria-hidden": "true", "{mark}" }
                                                        span { class: "kit-rhr__who-text",
                                                            span { class: "kit-rhr__who-name", "{name}" }
                                                            span { class: "kit-rhr__who-role", "{role}" }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    svg { class: "kit-rhr__links", "viewBox": "0 0 {cw} {ch}",
                                        "preserveAspectRatio": "none", "aria-hidden": "true", "focusable": "false",
                                        for (from, to, solid) in edges.iter().copied() {
                                            {
                                                let d = connector_path((tasks[from].lane, from), (tasks[to].lane, to));
                                                let key = format!("{from}-{to}");
                                                rsx! {
                                                    path { key: "{key}", class: "kit-rhr__link", "data-solid": solid.then_some("true"), "d": "{d}" }
                                                }
                                            }
                                        }
                                    }
                                    for (ti, task) in tasks.iter().enumerate() {
                                        {
                                            let (x, y, w, h) = card_box(task.lane, ti);
                                            let style = format!(
                                                "left: {:.3}%; top: {:.3}%; width: {:.3}%; height: {:.3}%;",
                                                pct(x, cw), pct(y, ch), pct(w, cw), pct(h, ch)
                                            );
                                            let state = states[ti];
                                            let is_decision = task.needs_approval;
                                            let lane_label = lane_name(&lanes, task.lane);
                                            let aria = format!("{}, {}: {}", lane_label, state.word(), task.name);
                                            let id = format!("kit-rhr-{uid}-t{ti}");
                                            let key = task.id.clone();
                                            let name = task.name.clone();
                                            let state_key = state.key();
                                            let state_word = state.word();
                                            rsx! {
                                                button {
                                                    key: "{key}",
                                                    id: "{id}",
                                                    r#type: "button",
                                                    class: "kit-rhr__task",
                                                    style: "{style}",
                                                    "data-state": "{state_key}",
                                                    "data-decision": is_decision.then_some("true"),
                                                    "aria-label": "{aria}",
                                                    onclick: move |_| card.set(Some(ti)),
                                                    if is_decision {
                                                        span { class: "kit-rhr__diamond", "aria-hidden": "true", "◆" }
                                                    }
                                                    if state == TaskState::Running {
                                                        span { class: "kit-rhr__live", "aria-hidden": "true" }
                                                    }
                                                    span { class: "kit-rhr__task-name", "{name}" }
                                                    span { class: "kit-rhr__task-state", "{state_word}" }
                                                }
                                            }
                                        }
                                    }
                                    if let Some(ti) = open_card {
                                        {
                                            let task = tasks[ti].clone();
                                            let state = states[ti];
                                            let lane_label = lane_name(&lanes, task.lane);
                                            let started = clock(task.started_at);
                                            let approve_target = task.clone();
                                            let reject_target = task.clone();
                                            let can_decide = state == TaskState::WaitingApproval && task.needs_approval;
                                            let return_id = format!("kit-rhr-{uid}-t{ti}");
                                            let title = task.name.clone();
                                            let output = task.output.clone();
                                            let state_word = state.word();
                                            rsx! {
                                                section { class: "kit-rhr__card", "aria-label": "Task detail",
                                                    div { class: "kit-rhr__card-head",
                                                        h3 { class: "kit-rhr__card-title", "{title}" }
                                                        button {
                                                            r#type: "button",
                                                            class: "kit-rhr__ghost",
                                                            onclick: move |_| {
                                                                card.set(None);
                                                                focus_after_frame(&return_id);
                                                            },
                                                            "Close"
                                                        }
                                                    }
                                                    dl { class: "kit-rhr__facts",
                                                        dt { "Lane" }
                                                        dd { "{lane_label}" }
                                                        dt { "State" }
                                                        dd { "{state_word}" }
                                                        dt { "Started" }
                                                        dd { "{started} UTC" }
                                                        dt { "Output" }
                                                        dd { "{output}" }
                                                    }
                                                    if can_decide {
                                                        div { class: "kit-rhr__decide",
                                                            button {
                                                                r#type: "button",
                                                                class: "kit-rhr__primary",
                                                                onclick: move |_| decide(approve_target.clone(), true),
                                                                "Approve"
                                                            }
                                                            button {
                                                                r#type: "button",
                                                                class: "kit-rhr__risky",
                                                                onclick: move |_| decide(reject_target.clone(), false),
                                                                "Reject"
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

                        div { class: "kit-rhr__divider", role: "separator", tabindex: "0",
                            "aria-orientation": "horizontal",
                            "aria-label": "Resize diagram and list",
                            "aria-valuemin": "20",
                            "aria-valuemax": "80",
                            "aria-valuenow": "{split_pct:.0}",
                            "aria-valuetext": "Diagram {split_pct:.0} percent",
                            onpointerdown: move |event: PointerEvent| {
                                let start_y = event.client_coordinates().y;
                                drag.set(Some((start_y, split(), 0.0)));
                                let measure = region.peek().clone();
                                spawn(async move {
                                    let Some(measure) = measure else {
                                        return;
                                    };
                                    if let Ok(rect) = measure.get_client_rect().await {
                                        if let Some(current) = drag.write().as_mut() {
                                            current.2 = rect.size.height;
                                        }
                                    }
                                });
                            },
                            ondoubleclick: move |_| split.set(DEFAULT_SPLIT),
                            onkeydown: move |event: KeyboardEvent| {
                                let step = if event.modifiers().shift() {
                                    SPLIT_STEP_LARGE
                                } else {
                                    SPLIT_STEP
                                };
                                match event.key() {
                                    Key::ArrowUp => split.set(clamp_split(split() - step)),
                                    Key::ArrowDown => split.set(clamp_split(split() + step)),
                                    Key::Home => split.set(SPLIT_MIN),
                                    Key::End => split.set(SPLIT_MAX),
                                    _ => {}
                                }
                            },
                        }

                        section { class: "kit-rhr__list", "aria-label": "Hand-offs",
                            div { class: "kit-rhr__cols", "aria-hidden": "true",
                                span { "From" }
                                span { "To" }
                                span { class: "kit-rhr__col-what", "What changed hands" }
                                span { class: "kit-rhr__col-state", "State" }
                                span { "At" }
                            }
                            if loading {
                                for n in 0..4 {
                                    div { key: "ph-{n}", class: "kit-rhr__ph kit-rhr__ph--row", "aria-hidden": "true" }
                                }
                            } else if rows.is_empty() {
                                p { class: "kit-rhr__none", "No hand-offs yet." }
                            } else {
                                ul { class: "kit-rhr__rows", role: "list",
                                    onkeydown: move |event: KeyboardEvent| {
                                        let delta: isize = match event.key() {
                                            Key::ArrowDown => 1,
                                            Key::ArrowUp => -1,
                                            _ => return,
                                        };
                                        if row_count == 0 {
                                            return;
                                        }
                                        let next = (focused_row() as isize + delta)
                                            .clamp(0, row_count as isize - 1) as usize;
                                        focused_row.set(next);
                                        focus_id(&format!("kit-rhr-{uid}-r{next}"));
                                    },
                                    for (ri, row) in rows.iter().enumerate() {
                                        {
                                            let is_open = open_rows().contains(&row.key);
                                            let from_name = lane_name(&lanes, row.from);
                                            let to_name = lane_name(&lanes, row.to);
                                            let time = clock(row.at);
                                            let open_word = if is_open { "open" } else { "closed" };
                                            let label = format!(
                                                "From {from_name}, to {to_name}, {}, {}, {time} UTC, {open_word}",
                                                row.what, row.state.word()
                                            );
                                            let row_id = format!("kit-rhr-{uid}-r{ri}");
                                            let key = row.key.clone();
                                            let toggle_key = row.key.clone();
                                            let flagged = row.flagged;
                                            let from_task = row.from_task.map(|i| tasks[i].clone());
                                            let to_task = row.to_task.map(|j| tasks[j].clone());
                                            let gave = from_task.as_ref().map_or_else(
                                                || format!("{from_name}, the owner's request"),
                                                |task| format!("{from_name}: {}", task.name),
                                            );
                                            let took = to_task.as_ref().map_or_else(
                                                || to_name.clone(),
                                                |task| format!("{to_name}: {}", task.name),
                                            );
                                            let state_key = row.state.key();
                                            let what = row.what.clone();
                                            let state_word = row.state.word();
                                            rsx! {
                                                li { key: "{key}", class: "kit-rhr__row", "data-state": "{state_key}",
                                                    "data-flagged": flagged.then_some("true"),
                                                    div { class: "kit-rhr__row-main",
                                                        button {
                                                            id: "{row_id}",
                                                            r#type: "button",
                                                            class: "kit-rhr__row-toggle",
                                                            "aria-label": "{label}",
                                                            "aria-expanded": if is_open { "true" } else { "false" },
                                                            onfocus: move |_| focused_row.set(ri),
                                                            onclick: move |_| {
                                                                let mut list = open_rows();
                                                                if let Some(p) = list.iter().position(|k| *k == toggle_key) {
                                                                    list.remove(p);
                                                                } else {
                                                                    list.push(toggle_key.clone());
                                                                }
                                                                open_rows.set(list);
                                                            },
                                                            span { class: "kit-rhr__cell kit-rhr__cell-from", "{from_name}" }
                                                            span { class: "kit-rhr__cell kit-rhr__cell-to", "{to_name}" }
                                                            span { class: "kit-rhr__cell kit-rhr__cell-what", "{what}" }
                                                            span { class: "kit-rhr__cell kit-rhr__cell-state", "data-state": "{state_key}",
                                                                span { class: "kit-rhr__badge", "{state_word}" }
                                                            }
                                                            span { class: "kit-rhr__cell kit-rhr__cell-at", "{time}" }
                                                        }
                                                        if flagged {
                                                            span { class: "kit-rhr__tag", "Needs you" }
                                                            if let Some(target) = to_task.clone() {
                                                                {
                                                                    let approve_label = format!("Approve: {}", target.name);
                                                                    let reject_label = format!("Reject: {}", target.name);
                                                                    let approve_target = target.clone();
                                                                    rsx! {
                                                                        div { class: "kit-rhr__row-actions",
                                                                            button {
                                                                                r#type: "button",
                                                                                class: "kit-rhr__primary",
                                                                                "aria-label": "{approve_label}",
                                                                                onclick: move |_| decide(approve_target.clone(), true),
                                                                                "Approve"
                                                                            }
                                                                            button {
                                                                                r#type: "button",
                                                                                class: "kit-rhr__risky",
                                                                                "aria-label": "{reject_label}",
                                                                                onclick: move |_| decide(target.clone(), false),
                                                                                "Reject"
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    div { class: "kit-rhr__detail", "data-open": is_open.then_some("true"),
                                                        div { class: "kit-rhr__detail-inner",
                                                            dl { class: "kit-rhr__facts",
                                                                dt { "Gave the work" }
                                                                dd { "{gave}" }
                                                                dt { "Took the work" }
                                                                dd { "{took}" }
                                                                dt { "Time" }
                                                                dd { "{time} UTC, {state_word}" }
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
            }
        }
    }
}

fn status_key(status: RunStatus) -> &'static str {
    match status {
        RunStatus::NotStarted => "not-started",
        RunStatus::Running => "running",
        RunStatus::Waiting => "waiting",
        RunStatus::Shipped => "shipped",
        RunStatus::Stopped => "stopped",
        RunStatus::Rejected => "rejected",
    }
}
