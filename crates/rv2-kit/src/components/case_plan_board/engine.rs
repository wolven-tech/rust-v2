//! Run state for the case plan board: a case's stages, items, tasks and
//! milestones, and the engine that moves a run forward. Nothing here touches
//! the DOM, so the rules are tested without a renderer.

use std::collections::{BTreeMap, BTreeSet};

/// Run time per engine step, which is also the browser timer period.
pub(super) const TICK_MS: u64 = 200;
const READY_MS: u64 = 600;
const STARTING_MS: u64 = 500;
pub(super) const DEFAULT_DURATION_MS: u64 = 3_000;
const AUTO_APPROVE_MS: u64 = 1_200;
const LOOP_PAUSE_MS: u64 = 1_500;
pub(super) type RunMap = BTreeMap<String, Run>;

/// One case: its stages, case file, tasks and milestones.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct CaseFile {
    pub case_id: String,
    pub name: String,
    pub detail: Option<String>,
    pub accent: Option<String>,
    pub stages: Vec<Stage>,
    pub items: Vec<Item>,
    pub tasks: Vec<Task>,
    pub milestones: Vec<Milestone>,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Stage {
    pub id: String,
    pub label: String,
}

/// A document in the case file. It shows as pending until `arrives_at_ms`.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Item {
    pub id: String,
    pub label: String,
    pub arrives_at_ms: Option<u64>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TaskKind {
    #[default]
    Agent,
    Person,
    Tool,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Task {
    pub id: String,
    pub stage_id: String,
    pub label: String,
    pub kind: TaskKind,
    pub performer: String,
    pub agent_id: Option<String>,
    pub accent: Option<String>,
    pub avatar: Option<String>,
    pub logo: Option<String>,
    /// Ids of items, tasks and milestones this task waits for.
    pub entry: Vec<String>,
    pub optional: bool,
    pub duration_ms: Option<u64>,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Milestone {
    pub id: String,
    pub stage_id: String,
    pub label: String,
    /// Ids of items, tasks and milestones that must all be in place.
    pub entry: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Phase {
    Dormant,
    #[default]
    Waiting,
    Ready,
    Starting,
    Working,
    Awaiting,
    Done,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct TaskRun {
    pub phase: Phase,
    /// Ms in the current phase; progress while working.
    pub ms: u64,
    pub started_ms: Option<u64>,
    pub finished_ms: Option<u64>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rules {
    pub auto_approve: bool,
    pub loop_case: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub enum RunEvent {
    Started(String),
    Finished(String),
    Arrived(String),
    Reached(String),
    Closed,
}

/// The state of one case run. Times are run time in ms since the run began.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Run {
    pub elapsed_ms: u64,
    pub tasks: BTreeMap<String, TaskRun>,
    pub arrived: BTreeSet<String>,
    /// Milestone id to the run time it was reached.
    pub reached: BTreeMap<String, u64>,
    pub planned: BTreeSet<String>,
    pub paused: bool,
    pub closed: bool,
    pub closed_ms: u64,
}

fn arrived_at(item: &Item, clock: u64) -> bool {
    item.arrives_at_ms.is_none_or(|at| at <= clock)
}

/// Whether an item, task or milestone is in place.
pub fn is_satisfied(case: &CaseFile, run: &Run, id: &str) -> bool {
    satisfied(case, run, id, 0)
}

fn satisfied(case: &CaseFile, run: &Run, id: &str, depth: u8) -> bool {
    if depth > 8 {
        return false;
    }
    if case.items.iter().any(|i| i.id == id) {
        return run.arrived.contains(id);
    }
    if case.tasks.iter().any(|t| t.id == id) {
        return run.phase(id) == Phase::Done;
    }
    case.milestones
        .iter()
        .find(|m| m.id == id)
        .is_some_and(|m| m.entry.iter().all(|e| satisfied(case, run, e, depth + 1)))
}

/// Each entry id with whether it is in place, in the order the entry lists them.
pub fn waits_of(case: &CaseFile, run: &Run, entry: &[String]) -> Vec<(String, bool)> {
    entry
        .iter()
        .map(|id| {
            let label = label_of(case, id).unwrap_or(id.as_str());
            (label.to_string(), is_satisfied(case, run, id))
        })
        .collect()
}

fn label_of<'a>(case: &'a CaseFile, id: &str) -> Option<&'a str> {
    case.items
        .iter()
        .find(|i| i.id == id)
        .map(|i| i.label.as_str())
        .or_else(|| {
            case.tasks
                .iter()
                .find(|t| t.id == id)
                .map(|t| t.label.as_str())
        })
        .or_else(|| {
            case.milestones
                .iter()
                .find(|m| m.id == id)
                .map(|m| m.label.as_str())
        })
}

impl Run {
    /// A run at its first step. Planned optional tasks start waiting, the rest
    /// of the optional tasks stay dormant.
    pub fn fresh(case: &CaseFile, planned: &BTreeSet<String>, clock: u64) -> Self {
        let tasks = case
            .tasks
            .iter()
            .map(|t| {
                let phase = if t.optional && !planned.contains(&t.id) {
                    Phase::Dormant
                } else {
                    Phase::Waiting
                };
                (
                    t.id.clone(),
                    TaskRun {
                        phase,
                        ..TaskRun::default()
                    },
                )
            })
            .collect();
        let arrived = case
            .items
            .iter()
            .filter(|i| arrived_at(i, clock))
            .map(|i| i.id.clone())
            .collect();
        Self {
            tasks,
            arrived,
            planned: planned.clone(),
            ..Self::default()
        }
    }

    pub fn phase(&self, id: &str) -> Phase {
        self.tasks.get(id).map_or(Phase::Waiting, |t| t.phase)
    }

    /// Moves the run forward by `dt` ms unless it is held. Returns what changed.
    /// `clock` decides which items have arrived.
    pub fn advance(
        &mut self,
        case: &CaseFile,
        rules: Rules,
        dt: u64,
        held: bool,
        clock: u64,
    ) -> Vec<RunEvent> {
        let before = self.clone();
        for item in case.items.iter().filter(|i| arrived_at(i, clock)) {
            self.arrived.insert(item.id.clone());
        }
        let running = !(held || self.paused);
        if self.closed {
            if running && rules.loop_case {
                self.closed_ms += dt;
                if self.closed_ms >= LOOP_PAUSE_MS {
                    let planned = self.planned.clone();
                    *self = Self::fresh(case, &planned, clock);
                }
            }
        } else if running {
            self.elapsed_ms += dt;
            for task in &case.tasks {
                self.step_task(case, task, rules, dt);
            }
            for m in &case.milestones {
                if !self.reached.contains_key(&m.id) && satisfied(case, self, &m.id, 0) {
                    self.reached.insert(m.id.clone(), self.elapsed_ms);
                }
            }
            if self.required_done(case) {
                self.closed = true;
                self.closed_ms = 0;
            }
        }
        diff(case, &before, self)
    }

    /// A person's task moves to done. Only an awaiting task can be approved.
    pub fn approve(&mut self, id: &str) {
        if self.phase(id) == Phase::Awaiting {
            self.set_phase(id, Phase::Done);
        }
    }

    /// Plans a dormant optional task. A closed case opens again to run it.
    pub fn plan(&mut self, id: &str) {
        if self.phase(id) == Phase::Dormant {
            self.planned.insert(id.to_string());
            self.set_phase(id, Phase::Waiting);
            self.closed = false;
            self.closed_ms = 0;
        }
    }

    fn step_task(&mut self, case: &CaseFile, task: &Task, rules: Rules, dt: u64) {
        match self.phase(&task.id) {
            Phase::Waiting => {
                let ready = {
                    let run: &Run = self;
                    task.entry.iter().all(|e| satisfied(case, run, e, 0))
                };
                if ready {
                    self.set_phase(&task.id, Phase::Ready);
                }
            }
            Phase::Ready => {
                if self.tick_phase(&task.id, dt) >= READY_MS {
                    self.set_phase(&task.id, Phase::Starting);
                }
            }
            Phase::Starting => {
                if self.tick_phase(&task.id, dt) >= STARTING_MS {
                    let next = if task.kind == TaskKind::Person {
                        Phase::Awaiting
                    } else {
                        Phase::Working
                    };
                    self.set_phase(&task.id, next);
                }
            }
            Phase::Working => {
                let total = task.duration_ms.unwrap_or(DEFAULT_DURATION_MS);
                if self.tick_phase(&task.id, dt) >= total {
                    self.set_phase(&task.id, Phase::Done);
                }
            }
            Phase::Awaiting => {
                if rules.auto_approve && self.tick_phase(&task.id, dt) >= AUTO_APPROVE_MS {
                    self.set_phase(&task.id, Phase::Done);
                }
            }
            Phase::Dormant | Phase::Done => {}
        }
    }

    fn tick_phase(&mut self, id: &str, dt: u64) -> u64 {
        let entry = self.tasks.entry(id.to_string()).or_default();
        entry.ms += dt;
        entry.ms
    }

    fn set_phase(&mut self, id: &str, phase: Phase) {
        let now = self.elapsed_ms;
        let entry = self.tasks.entry(id.to_string()).or_default();
        entry.phase = phase;
        entry.ms = 0;
        if phase == Phase::Starting {
            entry.started_ms = Some(now);
        }
        if phase == Phase::Done {
            entry.finished_ms = Some(now);
        }
    }

    fn required_done(&self, case: &CaseFile) -> bool {
        let tasks_done = case.tasks.iter().all(|t| {
            let required = !t.optional || self.planned.contains(&t.id);
            !required || self.phase(&t.id) == Phase::Done
        });
        let milestones_reached = case
            .milestones
            .iter()
            .all(|m| self.reached.contains_key(&m.id));
        let any = !(case.tasks.is_empty() && case.milestones.is_empty());
        any && tasks_done && milestones_reached
    }
}

fn diff(case: &CaseFile, before: &Run, after: &Run) -> Vec<RunEvent> {
    let mut out = Vec::new();
    for item in &case.items {
        if after.arrived.contains(&item.id) && !before.arrived.contains(&item.id) {
            out.push(RunEvent::Arrived(item.id.clone()));
        }
    }
    for task in &case.tasks {
        let (was, now) = (before.phase(&task.id), after.phase(&task.id));
        if was == now {
            continue;
        }
        match now {
            Phase::Starting => out.push(RunEvent::Started(task.id.clone())),
            Phase::Done => out.push(RunEvent::Finished(task.id.clone())),
            _ => {}
        }
    }
    for m in &case.milestones {
        if after.reached.contains_key(&m.id) && !before.reached.contains_key(&m.id) {
            out.push(RunEvent::Reached(m.id.clone()));
        }
    }
    if after.closed && !before.closed {
        out.push(RunEvent::Closed);
    }
    out
}

pub(super) fn announcement(case: &CaseFile, events: &[RunEvent]) -> Option<String> {
    if events.is_empty() {
        return None;
    }
    let text = events
        .iter()
        .map(|event| match event {
            RunEvent::Started(id) => format!("{} started.", label_or_id(case, id)),
            RunEvent::Finished(id) => format!("{} finished.", label_or_id(case, id)),
            RunEvent::Arrived(id) => format!("{} arrived.", label_or_id(case, id)),
            RunEvent::Reached(id) => format!("{} reached.", label_or_id(case, id)),
            RunEvent::Closed => "Case closed.".to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ");
    Some(text)
}

fn label_or_id<'a>(case: &'a CaseFile, id: &'a str) -> &'a str {
    label_of(case, id).unwrap_or(id)
}

/// Fast-forwards the first case to `start_at_ms` of run time.
pub(super) fn start_map(
    cases: &[CaseFile],
    first: &str,
    planned: &BTreeSet<String>,
    rules: Rules,
    now_ms: Option<u64>,
    start_at_ms: u64,
) -> RunMap {
    let mut map = RunMap::new();
    if let Some(case) = cases.iter().find(|c| c.case_id == first) {
        let mut run = Run::fresh(case, planned, now_ms.unwrap_or(0));
        for _ in 0..start_at_ms / TICK_MS {
            if run.closed && !rules.loop_case {
                break;
            }
            let clock = now_ms.unwrap_or(run.elapsed_ms);
            run.advance(case, rules, TICK_MS, false, clock);
        }
        map.insert(first.to_string(), run);
    }
    map
}
