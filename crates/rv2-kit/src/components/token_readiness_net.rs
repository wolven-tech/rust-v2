//! Token readiness net: parallel steps that wait on each other, drawn as places (tokens) and step cards.
//!
//! A step is ready when every input place holds a token. Starting it reserves those tokens; finishing it removes
//! one token from each input and sends one to each output. A person step waits for Approve. `Net` is a pure state
//! machine on a logical clock; the component advances it every 100 ms in the browser.
//!
//! Design choice: a place is a circle with its label above it, so arcs leave its sides clear of text.
//! Design choice: the canvas is drawn at natural size and scaled to the card width, never above natural size. Below
//! `MIN_LEGIBLE_SCALE` it scrolls sideways inside its own container.
//! Design choice: the step detail is `rv2_affect::popover::Popover` anchored to its card. The card is the anchor, so
//! Escape returns focus to it.
//! Design choice: Fire and Approve are `aria-disabled`, not `disabled`, so a blocked action stays focusable and the
//! inputs it waits for are read out.
//! Design choice: the live region announces starts, approval waits and fires; token counts are announced only on
//! pause and finish.
//! Not implemented: a token does not travel along its arc. It leaves an input at completion and slides in at its
//! output.
//! Not implemented: the working light has no fading tail; it is one solid dash per arc.
//! Not implemented: an auto-run entry that has been passed is not fired again within the same pass; a loop restarts
//! the pass.
//! Browser checks: light travel and the one-shot completion light; the working sweep, name shimmer and mark twinkle;
//! the slower approval sweep and photo pulse; reduced motion (no continuous motion, tokens jump); scaling and sideways
//! scroll at phone width; popover placement, Escape focus return and press-outside close; Tab order; live wording.

use std::f64::consts::PI;

/// Logical milliseconds between clock updates in the browser.
const TICK_MS: u32 = 100;
/// Working time of a plain step, and of a person step once approved.
const DEFAULT_STEP_MS: u32 = 1200;
/// An agent step works for this many times the plain step time.
const AGENT_FACTOR: u32 = 2;
/// Time a token's light takes to reach an output; the token lands at the end of it.
const LIGHT_MS: u32 = 700;
/// Pause between a finished run and its restart when `loop_run` is set.
const RESTART_MS: u32 = 2000;
/// Smallest scale the canvas is drawn at; below it the canvas scrolls sideways.
pub const MIN_LEGIBLE_SCALE: f64 = 0.7;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlaceKind {
    #[default]
    Normal,
    /// Drawn as the final state; shows a completion mark once a token has arrived.
    End,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub id: String,
    pub label: String,
    pub column: f64,
    pub row: f64,
    pub tokens: u32,
    pub kind: PlaceKind,
}

impl Place {
    pub fn new(id: &str, label: &str, column: f64, row: f64) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            column,
            row,
            tokens: 0,
            kind: PlaceKind::Normal,
        }
    }

    pub fn with_tokens(mut self, tokens: u32) -> Self {
        self.tokens = tokens;
        self
    }

    pub fn end(mut self) -> Self {
        self.kind = PlaceKind::End;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AgentRef {
    pub id: String,
    pub name: String,
    /// Tints the agent tile. Left out, the agent takes an identity token by its order in the net.
    pub color: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PersonRef {
    pub name: String,
    /// A photo URL. Left out, the tile shows initials.
    pub photo: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Transition {
    pub id: String,
    pub label: String,
    pub column: f64,
    pub row: f64,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub agent: Option<AgentRef>,
    /// Makes the step a human decision. When both are set, the person decides.
    pub person: Option<PersonRef>,
}

impl Transition {
    pub fn new(id: &str, label: &str, column: f64, row: f64) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            column,
            row,
            inputs: Vec::new(),
            outputs: Vec::new(),
            agent: None,
            person: None,
        }
    }

    pub fn takes(mut self, places: &[&str]) -> Self {
        self.inputs = places.iter().map(|id| id.to_string()).collect();
        self
    }

    pub fn gives(mut self, places: &[&str]) -> Self {
        self.outputs = places.iter().map(|id| id.to_string()).collect();
        self
    }

    pub fn by_agent(mut self, id: &str, name: &str, color: Option<&str>) -> Self {
        self.agent = Some(AgentRef {
            id: id.into(),
            name: name.into(),
            color: color.map(String::from),
        });
        self
    }

    pub fn by_person(mut self, name: &str, photo: Option<&str>) -> Self {
        self.person = Some(PersonRef {
            name: name.into(),
            photo: photo.map(String::from),
        });
        self
    }
}

/// One entry of the auto-run list. An entry waits until it can fire; a `Together` entry fires its members at once.
#[derive(Clone, Debug, PartialEq)]
pub enum AutoRun {
    One(String),
    Together(Vec<String>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepStatus {
    WaitingForInputs,
    Ready,
    Working,
    NeedsApproval,
    Fired,
}

impl StepStatus {
    pub fn word(self) -> &'static str {
        match self {
            Self::WaitingForInputs => "Waiting for inputs",
            Self::Ready => "Ready",
            Self::Working => "Working",
            Self::NeedsApproval => "Needs approval",
            Self::Fired => "Fired",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::WaitingForInputs => "waiting",
            Self::Ready => "ready",
            Self::Working => "working",
            Self::NeedsApproval => "approval",
            Self::Fired => "fired",
        }
    }

    pub fn can_fire(self) -> bool {
        matches!(self, Self::Ready | Self::NeedsApproval)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunStatus {
    Running,
    Paused,
    Idle,
    Done,
}

impl RunStatus {
    pub fn word(self) -> &'static str {
        match self {
            Self::Running => "Running",
            Self::Paused => "Paused",
            Self::Idle => "Idle",
            Self::Done => "Done",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Paused => "paused",
            Self::Idle => "idle",
            Self::Done => "done",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetEvent {
    Started(usize),
    AwaitingPerson(usize),
    Fired(usize),
    Finished,
    Paused,
    Restarted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NetError {
    DuplicatePlace(String),
    DuplicateTransition(String),
    UnknownPlace { transition: String, place: String },
    UnknownTransition { auto_run: String },
}

impl std::fmt::Display for NetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DuplicatePlace(id) => write!(f, "place `{id}` is listed twice"),
            Self::DuplicateTransition(id) => write!(f, "step `{id}` is listed twice"),
            Self::UnknownPlace { transition, place } => {
                write!(f, "step `{transition}` names unknown place `{place}`")
            }
            Self::UnknownTransition { auto_run } => {
                write!(f, "auto_run names unknown step `{auto_run}`")
            }
        }
    }
}

#[derive(Clone, Debug)]
struct PlaceSlot {
    def: Place,
    tokens: u32,
    /// Tokens a working step has claimed; they stay in `tokens` until that step completes.
    reserved: u32,
    /// An end place that has received a token in this pass.
    arrived: bool,
}

#[derive(Clone, Debug)]
struct StepSlot {
    def: Transition,
    inputs: Vec<usize>,
    outputs: Vec<usize>,
    duration: u32,
    working_left: Option<u32>,
    /// Set on completion, cleared when a token next arrives at an input.
    fired_flag: bool,
    /// Set on completion, cleared when the pass restarts; feeds the fired counter.
    fired_pass: bool,
    /// Clock time of the last completion, for the one-shot light on its outputs.
    flash_at: Option<u32>,
    /// A person step has announced that it waits.
    awaiting: bool,
}

#[derive(Clone, Copy, Debug)]
struct Arrival {
    place: usize,
    due: u32,
}

/// The run state. Pure data and rules: no DOM, no timers. Time only moves in `advance`.
#[derive(Clone, Debug)]
pub struct Net {
    places: Vec<PlaceSlot>,
    steps: Vec<StepSlot>,
    auto: Vec<Vec<usize>>,
    cursor: usize,
    arrivals: Vec<Arrival>,
    clock: u32,
    paused: bool,
    done: bool,
    restart_at: Option<u32>,
    loop_run: bool,
    events: Vec<NetEvent>,
}

fn duration_of(def: &Transition, base: u32) -> u32 {
    match (&def.person, &def.agent) {
        (None, Some(_)) => base * AGENT_FACTOR,
        _ => base,
    }
}

impl Net {
    /// Builds the run from its definition. A dangling place or auto-run id is rejected here.
    pub fn new(
        places: &[Place],
        transitions: &[Transition],
        auto_run: &[AutoRun],
        loop_run: bool,
        base_ms: u32,
    ) -> Result<Self, NetError> {
        for (at, place) in places.iter().enumerate() {
            if places[..at].iter().any(|other| other.id == place.id) {
                return Err(NetError::DuplicatePlace(place.id.clone()));
            }
        }
        let place_at = |id: &str| places.iter().position(|p| p.id == id);
        let mut steps = Vec::with_capacity(transitions.len());
        for (at, def) in transitions.iter().enumerate() {
            if transitions[..at].iter().any(|other| other.id == def.id) {
                return Err(NetError::DuplicateTransition(def.id.clone()));
            }
            let resolve = |ids: &[String]| -> Result<Vec<usize>, NetError> {
                ids.iter()
                    .map(|id| {
                        place_at(id.as_str()).ok_or_else(|| NetError::UnknownPlace {
                            transition: def.id.clone(),
                            place: id.clone(),
                        })
                    })
                    .collect()
            };
            steps.push(StepSlot {
                def: def.clone(),
                inputs: resolve(def.inputs.as_slice())?,
                outputs: resolve(def.outputs.as_slice())?,
                duration: duration_of(def, base_ms),
                working_left: None,
                fired_flag: false,
                fired_pass: false,
                flash_at: None,
                awaiting: false,
            });
        }
        let mut auto = Vec::with_capacity(auto_run.len());
        for entry in auto_run {
            let names: Vec<&str> = match entry {
                AutoRun::One(id) => vec![id.as_str()],
                AutoRun::Together(ids) => ids.iter().map(String::as_str).collect(),
            };
            let mut group = Vec::with_capacity(names.len());
            for name in names {
                let at = steps.iter().position(|s| s.def.id == name).ok_or_else(|| {
                    NetError::UnknownTransition {
                        auto_run: name.to_string(),
                    }
                })?;
                group.push(at);
            }
            auto.push(group);
        }
        Ok(Self {
            places: places
                .iter()
                .map(|p| PlaceSlot {
                    def: p.clone(),
                    tokens: p.tokens,
                    reserved: 0,
                    arrived: false,
                })
                .collect(),
            steps,
            auto,
            cursor: 0,
            arrivals: Vec::new(),
            clock: 0,
            paused: false,
            done: false,
            restart_at: None,
            loop_run,
            events: Vec::new(),
        })
    }

    pub fn step_count(&self) -> usize {
        self.steps.len()
    }

    pub fn step_index(&self, id: &str) -> Option<usize> {
        self.steps.iter().position(|s| s.def.id == id)
    }

    pub fn tokens_at(&self, place: &str) -> Option<u32> {
        self.places
            .iter()
            .find(|p| p.def.id == place)
            .map(|p| p.tokens)
    }

    /// Tokens on places plus tokens still sliding toward an output.
    pub fn tokens_in_flight(&self) -> u32 {
        self.places.iter().map(|p| p.tokens).sum::<u32>() + self.arrivals.len() as u32
    }

    pub fn fired_count(&self) -> usize {
        self.steps.iter().filter(|s| s.fired_pass).count()
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Whether `advance` has anything to do. An idle or finished run needs no clock.
    pub fn is_busy(&self) -> bool {
        !self.paused
            && (self.cursor < self.auto.len()
                || !self.arrivals.is_empty()
                || self.restart_at.is_some()
                || self.steps.iter().any(|s| s.working_left.is_some()))
    }

    pub fn run_status(&self) -> RunStatus {
        if self.done {
            RunStatus::Done
        } else if self.paused {
            RunStatus::Paused
        } else if self.steps.iter().any(|s| s.working_left.is_some()) || !self.arrivals.is_empty() {
            RunStatus::Running
        } else {
            RunStatus::Idle
        }
    }

    /// Tokens on the step's inputs, counting a step's inputs even while it works on them.
    pub fn held_inputs(&self, step: usize) -> usize {
        self.steps[step]
            .inputs
            .iter()
            .filter(|&&p| self.places[p].tokens > 0)
            .count()
    }

    /// Each input's label and current token count.
    pub fn input_rows(&self, step: usize) -> Vec<(String, u32)> {
        self.steps[step]
            .inputs
            .iter()
            .map(|&p| (self.places[p].def.label.clone(), self.places[p].tokens))
            .collect()
    }

    pub fn output_labels(&self, step: usize) -> Vec<String> {
        self.steps[step]
            .outputs
            .iter()
            .map(|&p| self.places[p].def.label.clone())
            .collect()
    }

    /// Step indices in reading order: top to bottom, then left to right. Tab follows this order.
    pub fn canvas_order(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.steps.len()).collect();
        order.sort_by(|&a, &b| {
            let (x, y) = (&self.steps[a].def, &self.steps[b].def);
            x.row.total_cmp(&y.row).then(x.column.total_cmp(&y.column))
        });
        order
    }

    fn available_inputs(&self, step: usize) -> usize {
        self.steps[step]
            .inputs
            .iter()
            .filter(|&&p| self.places[p].tokens > self.places[p].reserved)
            .count()
    }

    pub fn status_of(&self, step: usize) -> StepStatus {
        let slot = &self.steps[step];
        if slot.working_left.is_some() {
            StepStatus::Working
        } else if self.available_inputs(step) == slot.inputs.len() {
            if slot.def.person.is_some() {
                StepStatus::NeedsApproval
            } else {
                StepStatus::Ready
            }
        } else if slot.fired_flag {
            StepStatus::Fired
        } else {
            StepStatus::WaitingForInputs
        }
    }

    /// Starts a ready step (or approves a waiting person step). `false` when it cannot fire.
    pub fn fire(&mut self, step: usize) -> bool {
        if !self.status_of(step).can_fire() {
            return false;
        }
        self.start(step);
        true
    }

    pub fn set_paused(&mut self, paused: bool) {
        if paused && !self.paused {
            self.events.push(NetEvent::Paused);
        }
        self.paused = paused;
    }

    /// Returns every place and step to its starting state and leaves the run paused until resumed.
    pub fn reset(&mut self) {
        self.restore();
        self.paused = true;
    }

    /// Moves the clock by `dt` ms: lands arrivals, completes finished work, starts auto-run entries, checks the end.
    pub fn advance(&mut self, dt: u32) {
        if self.paused {
            return;
        }
        self.clock = self.clock.saturating_add(dt);
        self.land_arrivals();
        self.run_working(dt);
        self.run_auto();
        self.check_done();
        self.note_awaiting();
    }

    pub fn take_events(&mut self) -> Vec<NetEvent> {
        std::mem::take(&mut self.events)
    }

    /// The live-region sentence for an event; `None` when nothing is announced.
    pub fn describe(&self, event: &NetEvent) -> Option<String> {
        let text = match *event {
            NetEvent::Started(step) => {
                let def = &self.steps[step].def;
                match (&def.person, &def.agent) {
                    (Some(person), _) => format!("{} approved by {}.", def.label, person.name),
                    (None, Some(agent)) => format!("{} started by {}.", def.label, agent.name),
                    (None, None) => format!("{} started.", def.label),
                }
            }
            NetEvent::AwaitingPerson(step) => {
                let def = &self.steps[step].def;
                let name = def.person.as_ref().map_or("a person", |p| p.name.as_str());
                format!("Waiting for {name} to approve {}.", def.label)
            }
            NetEvent::Fired(step) => format!("{} fired.", self.steps[step].def.label),
            NetEvent::Finished => format!("Run finished. {}", self.summary()),
            NetEvent::Paused => format!("Paused. {}", self.summary()),
            NetEvent::Restarted => return None,
        };
        Some(text)
    }

    fn summary(&self) -> String {
        format!(
            "{} tokens in flight, {} of {} fired.",
            self.tokens_in_flight(),
            self.fired_count(),
            self.steps.len()
        )
    }

    fn start(&mut self, step: usize) {
        let inputs = self.steps[step].inputs.clone();
        for place in inputs {
            self.places[place].reserved += 1;
        }
        let slot = &mut self.steps[step];
        slot.working_left = Some(slot.duration);
        slot.awaiting = false;
        self.events.push(NetEvent::Started(step));
    }

    fn complete(&mut self, step: usize) {
        let inputs = self.steps[step].inputs.clone();
        let outputs = self.steps[step].outputs.clone();
        for place in inputs {
            let slot = &mut self.places[place];
            slot.tokens = slot.tokens.saturating_sub(1);
            slot.reserved = slot.reserved.saturating_sub(1);
        }
        for (k, &place) in outputs.iter().enumerate() {
            let due = self.clock + LIGHT_MS * (k as u32 + 1);
            self.arrivals.push(Arrival { place, due });
        }
        let clock = self.clock;
        let slot = &mut self.steps[step];
        slot.working_left = None;
        slot.fired_flag = true;
        slot.fired_pass = true;
        slot.flash_at = Some(clock);
        slot.awaiting = false;
        self.events.push(NetEvent::Fired(step));
    }

    fn land_arrivals(&mut self) {
        let clock = self.clock;
        let mut landed = Vec::new();
        self.arrivals.retain(|arrival| {
            let due = arrival.due <= clock;
            if due {
                landed.push(arrival.place);
            }
            !due
        });
        for place in landed {
            let slot = &mut self.places[place];
            slot.tokens += 1;
            if slot.def.kind == PlaceKind::End {
                slot.arrived = true;
            }
            for step in &mut self.steps {
                if step.inputs.contains(&place) {
                    step.fired_flag = false;
                }
            }
        }
    }

    fn run_working(&mut self, dt: u32) {
        for step in 0..self.steps.len() {
            let Some(left) = self.steps[step].working_left else {
                continue;
            };
            if left > dt {
                self.steps[step].working_left = Some(left - dt);
            } else {
                self.complete(step);
            }
        }
    }

    /// Auto-run entries fire in order. An entry that is not yet ready blocks the entries after it; a person
    /// step in the list is skipped, since only Approve fires it.
    fn run_auto(&mut self) {
        while let Some(group) = self.auto.get(self.cursor).cloned() {
            let members: Vec<usize> = group
                .into_iter()
                .filter(|&s| self.steps[s].def.person.is_none())
                .collect();
            if members.is_empty() {
                self.cursor += 1;
                continue;
            }
            let ready = members
                .iter()
                .all(|&s| matches!(self.status_of(s), StepStatus::Ready | StepStatus::Working));
            if !ready {
                break;
            }
            for s in members {
                if self.status_of(s) == StepStatus::Ready {
                    self.start(s);
                }
            }
            self.cursor += 1;
        }
    }

    fn check_done(&mut self) {
        let ends = self
            .places
            .iter()
            .filter(|p| p.def.kind == PlaceKind::End)
            .count();
        let filled = self
            .places
            .iter()
            .filter(|p| p.def.kind == PlaceKind::End && p.tokens > 0)
            .count();
        if ends > 0 && filled == ends && !self.done {
            self.done = true;
            self.events.push(NetEvent::Finished);
            if self.loop_run {
                self.restart_at = Some(self.clock + RESTART_MS);
            }
        }
        if self.restart_at.is_some_and(|at| self.clock >= at) {
            self.restart();
        }
    }

    fn restart(&mut self) {
        self.restore();
        self.events.push(NetEvent::Restarted);
    }

    fn restore(&mut self) {
        for place in &mut self.places {
            place.tokens = place.def.tokens;
            place.reserved = 0;
            place.arrived = false;
        }
        for step in &mut self.steps {
            step.working_left = None;
            step.fired_flag = false;
            step.fired_pass = false;
            step.flash_at = None;
            step.awaiting = false;
        }
        self.arrivals.clear();
        self.cursor = 0;
        self.done = false;
        self.restart_at = None;
    }

    fn note_awaiting(&mut self) {
        for step in 0..self.steps.len() {
            let waiting = self.status_of(step) == StepStatus::NeedsApproval;
            let slot = &mut self.steps[step];
            if waiting && !slot.awaiting {
                slot.awaiting = true;
                self.events.push(NetEvent::AwaitingPerson(step));
            } else if !waiting {
                slot.awaiting = false;
            }
        }
    }
}

/// Number of dots drawn in a place for `count` tokens; more than six are counted in the title only.
pub fn dot_offsets(count: u32) -> Vec<(f64, f64)> {
    match count {
        0 => Vec::new(),
        1 => vec![(0.0, 0.0)],
        _ => {
            let shown = count.min(6);
            (0..shown)
                .map(|i| {
                    let angle = -PI / 2.0 + f64::from(i) * 2.0 * PI / f64::from(shown);
                    (angle.cos() * 6.5, angle.sin() * 6.5)
                })
                .collect()
        }
    }
}

/// Scale the canvas is drawn at: 1 when it fits or nothing is measured yet, else the width ratio, never below
/// `MIN_LEGIBLE_SCALE`.
pub fn fit_scale(natural: f64, available: Option<f64>) -> f64 {
    match available {
        Some(width) if width > 0.0 && natural > width => (width / natural).max(MIN_LEGIBLE_SCALE),
        _ => 1.0,
    }
}

/// Accessible name of a step card: `Integrate, QA agent, waiting for inputs`.
pub fn accessible_name(label: &str, who: &str, status: StepStatus) -> String {
    let word = status.word().to_lowercase();
    if who.is_empty() {
        format!("{label}, {word}")
    } else {
        format!("{label}, {who}, {word}")
    }
}

/// `1/2 inputs`: how many inputs of a step currently hold a token.
pub fn inputs_text(held: usize, total: usize) -> String {
    format!("{held}/{total} inputs")
}

mod view;

pub use view::TokenReadinessNet;
