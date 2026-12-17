//! `read_only` on the components a host renders and acts beside: no action control renders,
//! and no key or pointer path changes the component's data.
//!
//! The VirtualDom tests send every listener the component registers each key, pointer, drag
//! and click event the harness knows, then check that no data callback fired and that the
//! rendered markup is what it was. Each one has an editable twin that must reach a data
//! callback through the same events, so a harness that dispatched nothing would fail.

use std::any::Any;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use dioxus::dioxus_core::{ElementId, Mutation};
use dioxus::html::input_data::MouseButton;
use dioxus::html::point_interaction::SerializedPointInteraction;
use dioxus::html::{
    Code, HtmlEvent, Location, Modifiers, PlatformEventData, SerializedHtmlEventConverter,
    SerializedKeyboardData, SerializedMouseData,
};
use dioxus::prelude::*;
use serde_json::json;

/// A mounted component, the listeners it has registered and a way to send them events.
struct Harness {
    dom: VirtualDom,
    listeners: BTreeMap<usize, BTreeSet<String>>,
    /// Bumped each time an element id gains a listener. Dioxus reuses the ids of removed
    /// elements without a mutation saying so, and this tells a reused id from the old one.
    generation: BTreeMap<usize, usize>,
}

/// Sends of one event name before the fuzz stops following elements that re-create
/// themselves, such as a collapse control whose click renders an expand control.
const MAX_SENDS: usize = 200;

impl Harness {
    fn new(app: fn() -> Element) -> Self {
        dioxus::html::set_event_converter(Box::new(SerializedHtmlEventConverter));
        let mut dom = VirtualDom::new(app);
        let edits = dom.rebuild_to_vec().edits;
        let mut harness = Self {
            dom,
            listeners: BTreeMap::new(),
            generation: BTreeMap::new(),
        };
        harness.record(edits);
        harness.pump();
        harness
    }

    fn record(&mut self, edits: Vec<Mutation>) {
        for edit in edits {
            match edit {
                Mutation::NewEventListener { name, id } => {
                    *self.generation.entry(id.0).or_default() += 1;
                    self.listeners.entry(id.0).or_default().insert(name);
                }
                Mutation::RemoveEventListener { name, id } => {
                    if let Some(names) = self.listeners.get_mut(&id.0) {
                        names.remove(&name);
                    }
                }
                _ => {}
            }
        }
    }

    /// Runs tasks and effects and applies the renders they cause.
    fn pump(&mut self) {
        for _ in 0..20 {
            self.dom.process_events();
            let edits = self.dom.render_immediate_to_vec().edits;
            if edits.is_empty() {
                self.dom.process_events();
                let more = self.dom.render_immediate_to_vec().edits;
                if more.is_empty() {
                    return;
                }
                self.record(more);
                continue;
            }
            self.record(edits);
        }
    }

    fn html(&self) -> String {
        dioxus_ssr::render(&self.dom)
    }

    fn targets(&self, name: &str) -> Vec<usize> {
        self.listeners
            .iter()
            .filter(|(_, names)| names.contains(name))
            .map(|(id, _)| *id)
            .collect()
    }

    /// Sends `name` to every element listening for it, including elements an earlier send
    /// re-created, once each.
    fn each(&mut self, name: &str, data: impl FnMut() -> Rc<dyn Any>, times: usize) {
        self.each_in(name, data, times, false);
    }

    /// `each`, visiting elements from the highest id down when `reverse` is set.
    fn each_in(
        &mut self,
        name: &str,
        mut data: impl FnMut() -> Rc<dyn Any>,
        times: usize,
        reverse: bool,
    ) {
        let mut done = BTreeSet::new();
        let mut sends = 0;
        loop {
            let mut targets = self.targets(name);
            if reverse {
                targets.reverse();
            }
            let Some(target) = targets
                .into_iter()
                .map(|id| (id, self.generation.get(&id).copied().unwrap_or(0)))
                .find(|target| !done.contains(target))
            else {
                return;
            };
            done.insert(target);
            for _ in 0..times {
                self.send(name, target.0, data());
            }
            sends += 1;
            if sends >= MAX_SENDS {
                return;
            }
        }
    }

    fn send(&mut self, name: &str, id: usize, data: Rc<dyn Any>) {
        self.dom
            .runtime()
            .handle_event(name, Event::new(data, true), ElementId(id));
        self.pump();
    }

    /// Every key, pointer, drag and click path the harness knows, on every listener for it.
    /// Each element is clicked twice so a toggle that only changes the view ends where it began.
    /// Clicks run from the last element to the first and then back, so a control that closes a
    /// panel does not always hide the panel's own controls before they are reached.
    fn fuzz(&mut self) {
        for (key, modifiers) in keys() {
            self.each("keydown", || keyboard(key.clone(), modifiers), 1);
        }
        for kind in ["touch", "mouse"] {
            for name in [
                "pointerdown",
                "pointermove",
                "pointerup",
                "pointerdown",
                "pointercancel",
            ] {
                self.each(name, || event(name, pointer(kind)), 1);
            }
        }
        for name in ["dragstart", "dragenter", "dragover", "drop", "dragend"] {
            self.each(name, || event(name, drag()), 1);
        }
        for name in ["mousedown", "mouseup", "dblclick"] {
            self.each(name, || event(name, mouse()), 1);
        }
        self.each_in("click", || event("click", mouse()), 2, true);
        self.each("click", || event("click", mouse()), 2);
    }
}

fn keys() -> Vec<(Key, Modifiers)> {
    let none = Modifiers::empty();
    let mut keys = vec![
        (Key::Enter, none),
        (Key::Character(" ".into()), none),
        (Key::Escape, none),
        (Key::Delete, none),
        (Key::Backspace, none),
        (Key::Home, none),
        (Key::End, none),
        (Key::Character("a".into()), none),
        (Key::Character("n".into()), none),
        (Key::Character("j".into()), none),
        (Key::Character("k".into()), none),
        (Key::Character("z".into()), Modifiers::CONTROL),
        (Key::Character("z".into()), Modifiers::META),
        (Key::Enter, Modifiers::CONTROL),
        (Key::Enter, Modifiers::META),
    ];
    for arrow in [
        Key::ArrowLeft,
        Key::ArrowRight,
        Key::ArrowUp,
        Key::ArrowDown,
    ] {
        keys.push((arrow.clone(), none));
        keys.push((arrow.clone(), Modifiers::ALT));
        keys.push((arrow, Modifiers::SHIFT));
    }
    keys
}

fn keyboard(key: Key, modifiers: Modifiers) -> Rc<dyn Any> {
    let data = SerializedKeyboardData::new(
        key,
        Code::Unidentified,
        Location::Standard,
        false,
        modifiers,
        false,
    );
    Rc::new(PlatformEventData::new(Box::new(data)))
}

fn event(name: &str, data: serde_json::Value) -> Rc<dyn Any> {
    let event: HtmlEvent = serde_json::from_value(json!({
        "element": 0,
        "name": name,
        "bubbles": true,
        "data": data,
    }))
    .unwrap_or_else(|error| panic!("{name}: {error}"));
    event.data.into_any()
}

fn mouse() -> serde_json::Value {
    serde_json::to_value(SerializedMouseData::default()).unwrap()
}

fn pointer(kind: &str) -> serde_json::Value {
    let mut value = serde_json::to_value(SerializedPointInteraction::default()).unwrap();
    let extra = json!({
        "pointer_id": 1,
        "width": 1.0,
        "height": 1.0,
        "pressure": 0.5,
        "tangential_pressure": 0.0,
        "tilt_x": 0,
        "tilt_y": 0,
        "twist": 0,
        "pointer_type": kind,
        "is_primary": true,
        "trigger_button": serde_json::to_value(Some(MouseButton::Primary)).unwrap(),
    });
    for (key, field) in extra.as_object().unwrap() {
        value[key] = field.clone();
    }
    value
}

fn drag() -> serde_json::Value {
    json!({
        "mouse": serde_json::to_value(SerializedPointInteraction::default()).unwrap(),
        "data_transfer": { "items": [], "files": [], "effect_allowed": "all", "drop_effect": "move" },
    })
}

thread_local! {
    static DATA_CALLS: Cell<usize> = const { Cell::new(0) };
    static OPENS: Cell<usize> = const { Cell::new(0) };
}

fn data_call() {
    DATA_CALLS.with(|calls| calls.set(calls.get() + 1));
}

fn opened() {
    OPENS.with(|calls| calls.set(calls.get() + 1));
}

fn data_calls() -> usize {
    DATA_CALLS.with(Cell::get)
}

fn opens() -> usize {
    OPENS.with(Cell::get)
}

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

/// Fuzzes a read-only component and its editable twin, comparing the whole markup.
fn holds_read_only(read_only: fn() -> Element, editable: fn() -> Element) {
    holds_read_only_data(read_only, editable, str::to_string);
}

/// Fuzzes a read-only component and its editable twin. `data` picks the part of the markup
/// that shows the component's data, for components whose view toggles (collapse, say) the
/// fuzz may leave in another state.
fn holds_read_only_data(
    read_only: fn() -> Element,
    editable: fn() -> Element,
    data: fn(&str) -> String,
) {
    DATA_CALLS.with(|calls| calls.set(0));
    let mut harness = Harness::new(editable);
    harness.fuzz();
    assert!(
        data_calls() > 0,
        "the editable twin never reached a data callback: the harness dispatched nothing"
    );

    DATA_CALLS.with(|calls| calls.set(0));
    let mut harness = Harness::new(read_only);
    let before = data(&harness.html());
    harness.fuzz();
    assert_eq!(data_calls(), 0, "a data callback fired in read_only");
    assert_eq!(data(&harness.html()), before, "read_only data changed");
}

/// The values of every `attribute="…"` in `html`, in order.
fn attribute_values(html: &str, attribute: &str) -> String {
    let needle = format!(" {attribute}=\"");
    html.split(&needle)
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect::<Vec<_>>()
        .join("|")
}

mod kanban {
    use rv2_kit::blocks::kanban_task_board::{KanbanTaskBoard, StatusColumn, TagOption, WorkItem};

    use super::*;

    fn work(id: &str, status: &str) -> WorkItem {
        WorkItem {
            id: id.into(),
            identifier_line: format!("ST-{id}"),
            title: format!("Task {id}"),
            status_id: status.into(),
            priority: 2,
            label_ids: vec!["bug".into()],
            assignee_id: None,
            due_in_days: Some(1),
            subtasks_done: 0,
            subtasks_total: 2,
            pull_request_ref: None,
        }
    }

    fn board(read_only: bool) -> Element {
        rsx! {
            KanbanTaskBoard {
                breadcrumb_segments: vec!["Flows".into()],
                status_columns: vec![
                    StatusColumn { id: "todo".into(), label: "To do".into() },
                    StatusColumn { id: "doing".into(), label: "Doing".into() },
                    StatusColumn { id: "done".into(), label: "Done".into() },
                ],
                work_items: vec![work("a", "todo"), work("b", "todo"), work("c", "doing")],
                tag_options: vec![TagOption { id: "bug".into(), label: "Bug".into() }],
                starred_ids: vec!["b".into()],
                read_only,
                on_items_update: move |_| data_call(),
                on_open: move |_| opened(),
            }
        }
    }

    fn read_only() -> Element {
        board(true)
    }

    fn editable() -> Element {
        board(false)
    }

    #[test]
    fn read_only_renders_no_action_control() {
        let html = render(read_only);
        assert!(html.contains("Task a"), "{html}");
        assert!(!html.contains("kit-kb__add"), "quick-add renders");
        assert!(!html.contains("kit-kb__quick"), "quick-add field renders");
        assert!(!html.contains("kit-kb__panel"), "detail panel renders");
        assert!(!html.contains("draggable=\"true\""), "cards drag");
        assert!(!html.contains("Star Task"), "star toggle renders");
        assert!(html.contains("★"), "a starred card lost its star");
    }

    #[test]
    fn read_only_keys_and_pointers_change_no_data() {
        holds_read_only(read_only, editable);
    }

    #[test]
    fn read_only_reports_open_on_click() {
        OPENS.with(|calls| calls.set(0));
        let mut harness = Harness::new(read_only);
        harness.fuzz();
        assert!(opens() > 0, "no card reported open");
        assert!(!harness.html().contains("kit-kb__panel"));
    }
}

mod run_card {
    use rv2_kit::agents::single_run_status_card::{
        PendingRequest, RunPhase, SingleRunStatusCard, StepRow, StepState, WorkerIdentity,
    };

    use super::*;

    fn step(key: &str, state: StepState) -> StepRow {
        StepRow {
            step_key: key.into(),
            step_label: format!("Step {key}"),
            step_kind: None,
            step_state: state,
            started_at_ms: Some(1_000),
            elapsed_ms: Some(2_000),
            tool_mark: None,
            tool_label: Some("shell".into()),
            detail_text: Some("ran it".into()),
            target_text: None,
        }
    }

    fn card(phase: RunPhase, read_only: bool) -> Element {
        rsx! {
            SingleRunStatusCard {
                run_phase: phase,
                worker_identity: WorkerIdentity {
                    display_label: "Builder".into(),
                    role_label: None,
                    mark: None,
                },
                step_rows: vec![step("a", StepState::Succeeded), step("b", StepState::InProgress)],
                started_at_ms: Some(1_000),
                pending_request: Some(PendingRequest {
                    request_title: "Run cargo test".into(),
                    request_command: None,
                }),
                error_text: Some("it broke".into()),
                clock_ms: Some(60_000),
                read_only,
                on_grant: move |()| data_call(),
                on_refuse: move |()| data_call(),
                on_hold: move |()| data_call(),
                on_resume: move |()| data_call(),
                on_stop: move |()| data_call(),
                on_retry: move |()| data_call(),
                on_open_log: move |()| data_call(),
            }
        }
    }

    const PHASES: [RunPhase; 5] = [
        RunPhase::Active,
        RunPhase::Held,
        RunPhase::AwaitingGrant,
        RunPhase::Errored,
        RunPhase::Stopped,
    ];

    #[test]
    fn read_only_renders_no_footer_action() {
        let apps: [fn() -> Element; 5] = [
            || card(RunPhase::Active, true),
            || card(RunPhase::Held, true),
            || card(RunPhase::AwaitingGrant, true),
            || card(RunPhase::Errored, true),
            || card(RunPhase::Stopped, true),
        ];
        assert_eq!(apps.len(), PHASES.len());
        for app in apps {
            let html = render(app);
            assert!(html.contains("Builder"), "{html}");
            assert!(!html.contains("kit-srsc__action"), "{html}");
        }
    }

    /// Phase, current step and clock: the card's data whether it is collapsed or open.
    fn shown(html: &str) -> String {
        let region = html.split('>').next().unwrap_or_default();
        format!(
            "{} {}",
            attribute_values(region, "aria-label"),
            attribute_values(region, "data-phase")
        )
    }

    #[test]
    fn read_only_keys_and_clicks_change_no_data() {
        holds_read_only_data(
            || card(RunPhase::AwaitingGrant, true),
            || card(RunPhase::AwaitingGrant, false),
            shown,
        );
    }

    #[test]
    fn read_only_errored_card_changes_no_data() {
        holds_read_only_data(
            || card(RunPhase::Errored, true),
            || card(RunPhase::Errored, false),
            shown,
        );
    }
}

mod canvas {
    use std::cell::RefCell;

    use rv2_kit::screens::automation_canvas::{
        AutomationCanvas, CanvasComment, CanvasEdge, CanvasNode, NodeKind, NodeStatus, Port,
    };

    use super::*;

    thread_local! {
        static SELECTS: RefCell<Vec<Option<String>>> = const { RefCell::new(Vec::new()) };
    }

    fn selects() -> Vec<Option<String>> {
        SELECTS.with(|list| list.borrow().clone())
    }

    fn node(id: &str, kind: NodeKind, x: f64, y: f64) -> CanvasNode {
        CanvasNode {
            id: id.into(),
            node_type: kind,
            node_title: format!("Step {id}"),
            subtitle: None,
            pos_x: x,
            pos_y: y,
            node_status: NodeStatus::Ready,
            chip: None,
        }
    }

    fn flow(read_only: bool, bare: bool, is_empty: bool, initial: Option<&str>) -> Element {
        rsx! {
            AutomationCanvas {
                canvas_nodes: vec![
                    node("t", NodeKind::Trigger, 40.0, 40.0),
                    node("a", NodeKind::Action, 40.0, 220.0),
                    node("l", NodeKind::Logic, 260.0, 220.0),
                ],
                canvas_edges: vec![CanvasEdge {
                    id: "t-a".into(),
                    source_node: "t".into(),
                    source_port: Port::Out,
                    target_node: "a".into(),
                }],
                canvas_comments: vec![CanvasComment {
                    id: "c1".into(),
                    pos_x: 300.0,
                    pos_y: 60.0,
                    comment_text: "Check this".into(),
                    author_name: Some("Ana".into()),
                    resolved: false,
                }],
                is_empty,
                read_only,
                bare,
                initial_selected: initial.map(str::to_string),
                on_change: move |_| data_call(),
                on_comments: move |_| data_call(),
                on_run: move |()| data_call(),
                on_publish: move |()| data_call(),
                on_select: move |id: Option<String>| SELECTS.with(|list| list.borrow_mut().push(id)),
            }
        }
    }

    /// Each step's name, kind, status and position, each link's path, and each comment.
    fn shown(html: &str) -> String {
        let steps: Vec<String> = html
            .split("class=\"kit-ac__node\"")
            .skip(1)
            .map(|rest| {
                let tag = rest.split('>').next().unwrap_or_default();
                format!(
                    "{} {}",
                    attribute_values(tag, "aria-label"),
                    attribute_values(tag, "style")
                )
            })
            .collect();
        let comments: Vec<&str> = html
            .split(" aria-label=\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .filter(|label| label.contains("omment by"))
            .collect();
        format!(
            "{}\n{}\n{}",
            steps.join("\n"),
            attribute_values(html, "d"),
            comments.join("\n")
        )
    }

    #[test]
    fn read_only_renders_no_action_control() {
        let html = render(|| flow(true, false, false, None));
        assert!(html.contains("Step a"), "{html}");
        for gone in [
            "kit-ac__palette",
            "Add node",
            "kit-ac__linkadd",
            "kit-ac__portadd",
            "aria-label=\"Comment\"",
            "Run area",
            "Start test run",
            "Step settings",
            "Publish",
        ] {
            assert!(!html.contains(gone), "{gone} renders in read_only");
        }
        assert!(html.contains("Fit to view"), "a view control was dropped");

        let empty = render(|| flow(true, false, true, None));
        assert!(
            !empty.contains("Add a trigger"),
            "the empty state offers Add a trigger"
        );
    }

    #[test]
    fn bare_renders_no_sidebar_and_no_breadcrumb() {
        let html = render(|| flow(false, true, false, None));
        assert!(html.contains("Step a"), "{html}");
        assert!(
            !html.contains("aria-label=\"Sidebar\""),
            "the sidebar renders"
        );
        assert!(
            !html.contains("aria-label=\"Breadcrumb\""),
            "the breadcrumb renders"
        );
        assert!(
            !html.contains("kit-ac__crumbs"),
            "the breadcrumb bar renders"
        );

        let framed = render(|| flow(false, false, false, None));
        assert!(framed.contains("aria-label=\"Sidebar\""));
        assert!(framed.contains("aria-label=\"Breadcrumb\""));
    }

    #[test]
    fn read_only_keys_and_pointers_change_no_data() {
        holds_read_only_data(
            || flow(true, false, false, None),
            || flow(false, false, false, None),
            shown,
        );
    }

    #[test]
    fn mounting_with_initial_selected_reports_nothing() {
        SELECTS.with(|list| list.borrow_mut().clear());
        let harness = Harness::new(|| flow(true, true, false, Some("a")));
        assert!(
            harness
                .html()
                .contains("aria-pressed=\"true\" aria-label=\"Step a"),
            "the initial step is not selected: {}",
            harness.html()
        );
        assert_eq!(selects(), Vec::<Option<String>>::new());
    }

    #[test]
    fn escape_reports_the_cleared_selection_once() {
        SELECTS.with(|list| list.borrow_mut().clear());
        let mut harness = Harness::new(|| flow(true, true, false, Some("a")));
        for id in harness.targets("keydown") {
            harness.send("keydown", id, keyboard(Key::Escape, Modifiers::empty()));
        }
        assert_eq!(selects(), vec![None]);
    }

    #[test]
    fn every_selection_path_reports_through_on_select() {
        SELECTS.with(|list| list.borrow_mut().clear());
        let mut harness = Harness::new(|| flow(true, true, false, None));
        harness.fuzz();
        let seen = selects();
        assert!(
            seen.iter().any(Option::is_some),
            "no step reported selected: {seen:?}"
        );
        assert!(
            seen.windows(2).all(|pair| pair[0] != pair[1]),
            "a selection was reported twice in a row: {seen:?}"
        );
    }
}

mod roster {
    use rv2_kit::screens::agent_roster::{AgentRoster, Provider, RosterEntry, RunState, cost_text};

    use super::*;

    fn entry(id: &str, cost: Option<f64>) -> RosterEntry {
        RosterEntry {
            id: id.into(),
            display_name: format!("Agent {id}"),
            role_label: "Builder".into(),
            identity_hue_token: None,
            model_name: "Claude".into(),
            model_provider: Provider::Anthropic,
            run_state: RunState::Working,
            current_activity: None,
            last_run_label: None,
            runs_this_week: 3,
            cost_this_week: cost,
            daily_run_counts: Vec::new(),
            owner_name: None,
            instruction_text: None,
            skill_names: Vec::new(),
            app_refs: Vec::new(),
            recent_tasks: Vec::new(),
        }
    }

    fn roster(read_only: bool, is_empty: bool) -> Element {
        rsx! {
            AgentRoster {
                roster_entries: vec![entry("a", Some(1.5)), entry("b", None)],
                initial_open_id: Some("a".to_string()),
                is_empty,
                read_only,
                on_pause: move |_| data_call(),
                on_message: move |_| data_call(),
                on_create: move |_| data_call(),
                on_open: move |_| opened(),
            }
        }
    }

    /// Every card's name, role and state, and the layout control names.
    fn cards(html: &str) -> String {
        attribute_values(html, "aria-label")
    }

    #[test]
    fn an_unknown_cost_shows_a_dash() {
        assert_eq!(cost_text(None), "—");
        assert_eq!(cost_text(Some(8.4)), "$8.40");
        let html = render(|| roster(true, false));
        assert!(html.contains("3 runs · $1.50"), "{html}");
        assert!(html.contains("3 runs · —"), "{html}");
    }

    #[test]
    fn read_only_renders_no_action_control() {
        let html = render(|| roster(true, false));
        assert!(html.contains("Agent a"), "{html}");
        assert!(!html.contains("New agent"), "New agent renders: {html}");
        assert!(
            !html.contains("kit-ro__panel"),
            "the detail panel renders: {html}"
        );
        assert!(!html.contains(">Pause<"), "Pause renders");
        assert!(!html.contains(">Message<"), "Message renders");

        let empty = render(|| roster(true, true));
        assert!(
            !empty.contains("New agent"),
            "the empty state offers New agent"
        );
    }

    #[test]
    fn read_only_keys_and_clicks_change_no_data() {
        holds_read_only_data(|| roster(true, false), || roster(false, false), cards);
    }

    #[test]
    fn read_only_reports_open_and_opens_no_panel() {
        OPENS.with(|calls| calls.set(0));
        let mut harness = Harness::new(|| roster(true, false));
        harness.fuzz();
        assert!(opens() >= 2, "{} cards reported open", opens());
        let html = harness.html();
        assert!(!html.contains("kit-ro__panel"), "{html}");
        assert!(!html.contains("kit-ro__form"), "{html}");
    }
}

mod task_board {
    use rv2_kit::screens::agent_task_board::{AgentRecord, AgentTaskBoard, TaskRecord, TaskState};

    use super::*;

    fn task(id: &str, state: TaskState) -> TaskRecord {
        TaskRecord {
            id: id.into(),
            entry_title: format!("Task {id}"),
            entry_description: None,
            agent_id: "builder".into(),
            task_state: state,
            started_at: None,
            elapsed_seconds: Some(42),
            source_count: None,
            tool_count: None,
            step_records: Vec::new(),
        }
    }

    fn board(read_only: bool, is_empty: bool) -> Element {
        board_of(
            vec![
                task("w", TaskState::Waiting),
                task("f", TaskState::Failed),
                task("r", TaskState::Running),
                task("d", TaskState::Done),
            ],
            read_only,
            is_empty,
        )
    }

    /// Only tasks whose panel offers a data action, so whichever task J/K leaves open,
    /// the editable twin can reach Approve, Reject or Retry.
    fn needs_board(read_only: bool) -> Element {
        board_of(
            vec![
                task("w", TaskState::Waiting),
                task("f", TaskState::Failed),
                task("v", TaskState::Waiting),
            ],
            read_only,
            false,
        )
    }

    fn board_of(tasks: Vec<TaskRecord>, read_only: bool, is_empty: bool) -> Element {
        rsx! {
            AgentTaskBoard {
                tasks,
                agents: vec![AgentRecord {
                    id: "builder".into(),
                    entry_name: "Builder".into(),
                    identity_hue_token: None,
                }],
                initial_task_id: Some("w".to_string()),
                is_empty,
                clock_ms: Some(1_000),
                read_only,
                on_approve: move |_| data_call(),
                on_reject: move |_| data_call(),
                on_retry: move |_| data_call(),
                on_create: move |_| data_call(),
                on_open: move |_| opened(),
            }
        }
    }

    /// The four tab counts: what the board holds, whichever tab or view is shown.
    fn counts(html: &str) -> String {
        html.split("kit-tb__count\">")
            .skip(1)
            .take(4)
            .filter_map(|rest| rest.split('<').next())
            .collect::<Vec<_>>()
            .join("|")
    }

    #[test]
    fn read_only_renders_no_action_control() {
        let html = render(|| board(true, false));
        assert!(html.contains("Task w"), "{html}");
        assert!(
            html.contains("kit-tb__panel"),
            "the open task lost its panel"
        );
        assert!(
            !html.contains("data-action"),
            "a panel action renders: {html}"
        );
        assert!(!html.contains("New task"), "New task renders: {html}");
        assert!(!html.contains("kit-tb__new"), "New task renders: {html}");

        let empty = render(|| board(true, true));
        assert!(
            !empty.contains("kit-tb__new"),
            "the empty state offers New task"
        );
    }

    #[test]
    fn read_only_keys_and_clicks_change_no_data() {
        holds_read_only_data(|| needs_board(true), || needs_board(false), counts);
    }

    #[test]
    fn read_only_empty_board_changes_no_data() {
        DATA_CALLS.with(|calls| calls.set(0));
        let mut harness = Harness::new(|| board(true, true));
        harness.fuzz();
        assert_eq!(data_calls(), 0);
        assert!(
            !harness.html().contains("kit-tb__form"),
            "the new-task form opened"
        );
    }

    #[test]
    fn read_only_reports_open_on_card_click_in_every_state() {
        OPENS.with(|calls| calls.set(0));
        let mut harness = Harness::new(|| board(true, false));
        for id in harness.targets("click") {
            harness.send("click", id, event("click", mouse()));
        }
        assert!(opens() >= 4, "{} cards reported open", opens());
    }
}
