//! Policy rule table: a decision shown as business rules, checked row by row against a request.
//!
//! Design choice: a condition is read in decision-table notation, and one that cannot be read is unknown, never a
//! match, so a malformed rule cannot pass silently.
//! Design choice: a rule stops at its first false cell, and hit policy First stops the whole check at the first match.
//! Every other policy checks each rule and reports every match.
//! Design choice: the rule rows are one Tab stop (roving tabindex); arrows, Home and End move between them.
//! Design choice: the staged check replays the evaluation the settled table shows, so the two cannot disagree.
//! Browser checks: rule-by-rule staging with the highlighted request chip; one live announcement per rule; the rule
//! card on Enter and Escape; instant settling under reduced motion; the note column leaving the table at narrow widths.
//! Not implemented: the rule card is inline rather than a modal dialog, so it has no focus trap; Unique and Priority
//! report every match and do not enforce uniqueness or order; quoted values have no escape sequences.

use dioxus::prelude::*;

use crate::internal::{KIT_CSS, class_list, focus_id, next_id, sleep};

const CSS: Asset = asset!("/assets/policy-rule-table.css");

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Number(f64),
    Text(String),
}

impl From<f64> for Value {
    fn from(number: f64) -> Self {
        Self::Number(number)
    }
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self::Text(text.to_string())
    }
}

/// A condition column. `format` turns the request's value into its chip text.
#[derive(Clone, Debug, PartialEq)]
pub struct InputColumn {
    pub id: String,
    pub label: String,
    pub column_type: Option<String>,
    pub format: Option<fn(&Value) -> String>,
    pub width: f64,
}

impl InputColumn {
    pub fn new(id: &str, label: &str) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
            column_type: None,
            format: None,
            width: 1.0,
        }
    }

    pub fn typed(mut self, column_type: &str) -> Self {
        self.column_type = Some(column_type.to_string());
        self
    }

    pub fn formatted(mut self, format: fn(&Value) -> String) -> Self {
        self.format = Some(format);
        self
    }

    pub fn weighted(mut self, width: f64) -> Self {
        self.width = width;
        self
    }
}

/// An outcome column, right of the divider.
#[derive(Clone, Debug, PartialEq)]
pub struct OutputColumn {
    pub id: String,
    pub label: String,
    pub width: f64,
}

impl OutputColumn {
    pub fn new(id: &str, label: &str) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
            width: 1.0,
        }
    }

    pub fn weighted(mut self, width: f64) -> Self {
        self.width = width;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Ok,
    Warn,
    Bad,
    Info,
}

impl Tone {
    fn attr(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warn => "warn",
            Self::Bad => "bad",
            Self::Info => "info",
        }
    }
}

/// One outcome cell: plain text, or a badge when `tone` is set.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OutputCell {
    pub text: String,
    pub tone: Option<Tone>,
    pub logo: Option<String>,
}

impl OutputCell {
    pub fn text(text: &str) -> Self {
        Self {
            text: text.to_string(),
            ..Self::default()
        }
    }

    pub fn toned(text: &str, tone: Tone) -> Self {
        Self {
            text: text.to_string(),
            tone: Some(tone),
            logo: None,
        }
    }

    pub fn logo(mut self, logo: &str) -> Self {
        self.logo = Some(logo.to_string());
        self
    }
}

/// One row. A missing input id in `when` means any value; empty `when` is a catch-all.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub id: String,
    pub when: Vec<(String, String)>,
    pub then: Vec<(String, OutputCell)>,
    pub note: Option<String>,
}

impl Rule {
    pub fn new(id: &str) -> Self {
        Self {
            id: id.to_string(),
            when: Vec::new(),
            then: Vec::new(),
            note: None,
        }
    }

    pub fn when(mut self, input: &str, condition: &str) -> Self {
        self.when.push((input.to_string(), condition.to_string()));
        self
    }

    pub fn then(mut self, output: &str, cell: OutputCell) -> Self {
        self.then.push((output.to_string(), cell));
        self
    }

    pub fn note(mut self, note: &str) -> Self {
        self.note = Some(note.to_string());
        self
    }

    pub fn is_catch_all(&self) -> bool {
        self.when.is_empty()
    }

    fn condition(&self, input: &str) -> Option<&str> {
        self.when
            .iter()
            .find(|(key, _)| key == input)
            .map(|(_, text)| text.as_str())
    }
}

/// The subject being decided: its person line, the value per input, and its place in the history foot.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Request {
    pub id: String,
    pub name: String,
    pub photo: Option<String>,
    pub source: Option<String>,
    pub detail: Option<String>,
    pub values: Vec<(String, Value)>,
}

impl Request {
    pub fn new(id: &str, name: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            ..Self::default()
        }
    }

    pub fn source(mut self, source: &str) -> Self {
        self.source = Some(source.to_string());
        self
    }

    pub fn detail(mut self, detail: &str) -> Self {
        self.detail = Some(detail.to_string());
        self
    }

    pub fn value(mut self, input: &str, value: impl Into<Value>) -> Self {
        self.values.push((input.to_string(), value.into()));
        self
    }

    pub fn value_of(&self, input: &str) -> Option<&Value> {
        self.values
            .iter()
            .find(|(key, _)| key == input)
            .map(|(_, value)| value)
    }
}

/// The deciding agent. Its mark animates while a check runs.
#[derive(Clone, Debug, PartialEq)]
pub struct AgentRef {
    pub id: String,
    pub name: String,
}

/// Hit policy, shown as its code in the table corner and its label in the head.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HitPolicy {
    Unique,
    #[default]
    First,
    Priority,
    Any,
    Collect,
}

impl HitPolicy {
    pub fn code(self) -> &'static str {
        match self {
            Self::Unique => "U",
            Self::First => "F",
            Self::Priority => "P",
            Self::Any => "A",
            Self::Collect => "C",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Unique => "Unique",
            Self::First => "First",
            Self::Priority => "Priority",
            Self::Any => "Any",
            Self::Collect => "Collect",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "U" => Some(Self::Unique),
            "F" => Some(Self::First),
            "P" => Some(Self::Priority),
            "A" => Some(Self::Any),
            "C" => Some(Self::Collect),
            _ => None,
        }
    }

    fn stops_at_first(self) -> bool {
        self == Self::First
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    True,
    False,
    Unknown,
}

#[derive(Clone, Debug, PartialEq)]
enum Item {
    Number(f64),
    Text(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
}

#[derive(Clone, Debug, PartialEq)]
enum Condition {
    Compare {
        op: Op,
        bound: Item,
    },
    Range {
        low: f64,
        low_closed: bool,
        high: f64,
        high_closed: bool,
    },
    OneOf {
        items: Vec<Item>,
        negated: bool,
    },
}

/// Checks one condition against one request value. A dash, an empty condition, or an absent value with a dash is true;
/// any other condition that cannot be read, or has no value, or does not fit the value's type, is unknown.
pub fn check_cell(condition: &str, value: Option<&Value>) -> Check {
    let text = condition.trim();
    if text.is_empty() || text == "-" {
        return Check::True;
    }
    let (Some(parsed), Some(value)) = (parse_condition(text), value) else {
        return Check::Unknown;
    };
    match verdict(&parsed, value) {
        Some(true) => Check::True,
        Some(false) => Check::False,
        None => Check::Unknown,
    }
}

fn parse_condition(text: &str) -> Option<Condition> {
    if let Some(inner) = text
        .strip_prefix("not(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        return Some(Condition::OneOf {
            items: parse_list(inner)?,
            negated: true,
        });
    }
    if text.starts_with('[') || text.starts_with('(') {
        return parse_range(text);
    }
    const OPS: [(&str, Op); 6] = [
        ("<=", Op::Le),
        (">=", Op::Ge),
        ("!=", Op::Ne),
        ("<", Op::Lt),
        (">", Op::Gt),
        ("=", Op::Eq),
    ];
    for (symbol, op) in OPS {
        if let Some(rest) = text.strip_prefix(symbol) {
            return Some(Condition::Compare {
                op,
                bound: parse_item(rest)?,
            });
        }
    }
    Some(Condition::OneOf {
        items: parse_list(text)?,
        negated: false,
    })
}

fn parse_range(text: &str) -> Option<Condition> {
    let low_closed = text.starts_with('[');
    let high_closed = text.ends_with(']');
    if !high_closed && !text.ends_with(')') {
        return None;
    }
    let body = text.get(1..text.len() - 1)?;
    let (low, high) = body.split_once("..")?;
    Some(Condition::Range {
        low: low.trim().parse().ok()?,
        low_closed,
        high: high.trim().parse().ok()?,
        high_closed,
    })
}

fn parse_item(text: &str) -> Option<Item> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    if let Some(quoted) = text
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
    {
        return Some(Item::Text(quoted.to_string()));
    }
    Some(match text.parse::<f64>() {
        Ok(number) => Item::Number(number),
        Err(_) => Item::Text(text.to_string()),
    })
}

/// Splits on commas outside quotes, so `"Gold", "Platinum"` is two items.
fn parse_list(text: &str) -> Option<Vec<Item>> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for ch in text.chars() {
        if ch == '"' {
            quoted = !quoted;
        }
        if ch == ',' && !quoted {
            parts.push(std::mem::take(&mut current));
        } else {
            current.push(ch);
        }
    }
    parts.push(current);
    parts.iter().map(|part| parse_item(part)).collect()
}

fn verdict(condition: &Condition, value: &Value) -> Option<bool> {
    match (condition, value) {
        (
            Condition::Compare {
                op,
                bound: Item::Number(bound),
            },
            Value::Number(v),
        ) => Some(compare(*op, *v, *bound)),
        (
            Condition::Compare {
                op: Op::Eq,
                bound: Item::Text(bound),
            },
            Value::Text(v),
        ) => Some(v == bound),
        (
            Condition::Compare {
                op: Op::Ne,
                bound: Item::Text(bound),
            },
            Value::Text(v),
        ) => Some(v != bound),
        (
            Condition::Range {
                low,
                low_closed,
                high,
                high_closed,
            },
            Value::Number(v),
        ) => Some(
            (if *low_closed { v >= low } else { v > low })
                && (if *high_closed { v <= high } else { v < high }),
        ),
        (Condition::OneOf { items, negated }, _) => {
            if !items.iter().any(|item| same_kind(item, value)) {
                return None;
            }
            let hit = items.iter().any(|item| matches_value(item, value));
            Some(hit != *negated)
        }
        _ => None,
    }
}

fn compare(op: Op, value: f64, bound: f64) -> bool {
    match op {
        Op::Lt => value < bound,
        Op::Le => value <= bound,
        Op::Gt => value > bound,
        Op::Ge => value >= bound,
        Op::Eq => value == bound,
        Op::Ne => value != bound,
    }
}

fn same_kind(item: &Item, value: &Value) -> bool {
    matches!(
        (item, value),
        (Item::Number(_), Value::Number(_)) | (Item::Text(_), Value::Text(_))
    )
}

fn matches_value(item: &Item, value: &Value) -> bool {
    match (item, value) {
        (Item::Number(a), Value::Number(b)) => a == b,
        (Item::Text(a), Value::Text(b)) => a == b,
        _ => false,
    }
}

/// How one rule came out. `NotEvaluated` is a rule below a First match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleStatus {
    Matched,
    Failed,
    Unknown,
    NotEvaluated,
}

/// Cells in input column order; `None` is a cell not evaluated after a false cell.
#[derive(Clone, Debug, PartialEq)]
pub struct RuleEval {
    pub cells: Vec<Option<Check>>,
    pub status: RuleStatus,
}

fn evaluate_rule(inputs: &[InputColumn], rule: &Rule, request: &Request) -> RuleEval {
    let mut cells = vec![None; inputs.len()];
    let mut status = RuleStatus::Matched;
    for (index, input) in inputs.iter().enumerate() {
        let condition = rule.condition(&input.id).unwrap_or("-");
        let check = check_cell(condition, request.value_of(&input.id));
        cells[index] = Some(check);
        match check {
            Check::True => {}
            Check::Unknown => status = RuleStatus::Unknown,
            Check::False => {
                status = RuleStatus::Failed;
                break;
            }
        }
    }
    RuleEval { cells, status }
}

/// Evaluates every rule in table order. Under First, the rules after the first match are not evaluated.
pub fn evaluate_rules(
    inputs: &[InputColumn],
    rules: &[Rule],
    request: &Request,
    policy: HitPolicy,
) -> Vec<RuleEval> {
    let mut stopped = false;
    rules
        .iter()
        .map(|rule| {
            if stopped {
                return RuleEval {
                    cells: vec![None; inputs.len()],
                    status: RuleStatus::NotEvaluated,
                };
            }
            let eval = evaluate_rule(inputs, rule, request);
            stopped = policy.stops_at_first() && eval.status == RuleStatus::Matched;
            eval
        })
        .collect()
}

/// Ids of the matching rules, in table order.
pub fn matched_ids(evals: &[RuleEval], rules: &[Rule]) -> Vec<String> {
    evals
        .iter()
        .zip(rules)
        .filter(|(eval, _)| eval.status == RuleStatus::Matched)
        .map(|(_, rule)| rule.id.clone())
        .collect()
}

pub fn matched_numbers(evals: &[RuleEval]) -> Vec<usize> {
    evals
        .iter()
        .enumerate()
        .filter(|(_, eval)| eval.status == RuleStatus::Matched)
        .map(|(index, _)| index + 1)
        .collect()
}

/// Where a check stands. `Checking` names the rule under test, how many of its cells have resolved, and the input
/// column being tested, which the request strip highlights.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Checking {
        rule: usize,
        revealed: usize,
        active: Option<usize>,
    },
    Settled,
}

/// A row's state as shown. `Checking` is the rule under test; `Skipped` is not evaluated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowState {
    Pending,
    Checking,
    Matched,
    Failed,
    Unknown,
    Skipped,
}

impl RowState {
    fn attr(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Checking => "checking",
            Self::Matched => "matched",
            Self::Failed => "failed",
            Self::Unknown => "unknown",
            Self::Skipped => "skipped",
        }
    }

    fn word(self) -> &'static str {
        match self {
            Self::Pending => "not checked yet",
            Self::Checking => "checking",
            Self::Matched => "matched",
            Self::Failed => "did not match",
            Self::Unknown => "unknown",
            Self::Skipped => "not evaluated",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellView {
    Pending,
    Skipped,
    Checked(Check),
}

#[derive(Clone, Debug, PartialEq)]
pub struct RowView {
    pub state: RowState,
    pub cells: Vec<CellView>,
}

fn pending_view(len: usize) -> RowView {
    RowView {
        state: RowState::Pending,
        cells: vec![CellView::Pending; len],
    }
}

fn cell_view(cell: Option<Check>) -> CellView {
    cell.map_or(CellView::Skipped, CellView::Checked)
}

fn settled_view(eval: &RuleEval) -> RowView {
    let state = match eval.status {
        RuleStatus::Matched => RowState::Matched,
        RuleStatus::Failed => RowState::Failed,
        RuleStatus::Unknown => RowState::Unknown,
        RuleStatus::NotEvaluated => RowState::Skipped,
    };
    RowView {
        state,
        cells: eval.cells.iter().map(|cell| cell_view(*cell)).collect(),
    }
}

/// What each row shows at `phase`: rules before the one under test are final, the one under test shows the cells
/// resolved so far, and rules after it are pending.
pub fn row_views(evals: &[RuleEval], phase: Phase) -> Vec<RowView> {
    evals
        .iter()
        .enumerate()
        .map(|(index, eval)| match phase {
            Phase::Idle => pending_view(eval.cells.len()),
            Phase::Checking { rule, .. } if index > rule => pending_view(eval.cells.len()),
            Phase::Checking { rule, revealed, .. } if index == rule => RowView {
                state: RowState::Checking,
                cells: eval
                    .cells
                    .iter()
                    .enumerate()
                    .map(|(column, cell)| {
                        if column < revealed {
                            cell_view(*cell)
                        } else {
                            CellView::Pending
                        }
                    })
                    .collect(),
            },
            Phase::Checking { .. } | Phase::Settled => settled_view(eval),
        })
        .collect()
}

fn checking_line(rule: usize, total: usize) -> String {
    format!("Checking rule {} of {total}", rule + 1)
}

fn settled_line(numbers: &[usize]) -> String {
    match numbers {
        [] => "Settled: no rule matched".to_string(),
        [one] => format!("Settled: rule {one} matched"),
        many => {
            let list: Vec<String> = many.iter().map(usize::to_string).collect();
            format!("Settled: rules {} matched", list.join(", "))
        }
    }
}

/// The visible status line for a phase.
pub fn status_line(phase: Phase, evals: &[RuleEval], request_name: &str) -> String {
    if evals.is_empty() {
        return "No rules to check".to_string();
    }
    match phase {
        Phase::Idle => format!("Ready to check {request_name}"),
        Phase::Checking { rule, .. } => checking_line(rule, evals.len()),
        Phase::Settled => settled_line(&matched_numbers(evals)),
    }
}

/// The row a rule-table key moves focus to, from row `current` of `count`.
pub fn step_focus(current: usize, count: usize, key: &Key) -> Option<usize> {
    match key {
        Key::ArrowDown => (current + 1 < count).then_some(current + 1),
        Key::ArrowUp => current.checked_sub(1),
        Key::Home => (count > 0).then_some(0),
        Key::End => count.checked_sub(1),
        _ => None,
    }
}

fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

fn value_text(value: Option<&Value>, format: Option<fn(&Value) -> String>) -> String {
    match (value, format) {
        (None, _) => "missing".to_string(),
        (Some(value), Some(format)) => format(value),
        (Some(Value::Number(number)), None) => number.to_string(),
        (Some(Value::Text(text)), None) => text.clone(),
    }
}

fn cell_parts(view: CellView) -> (&'static str, &'static str, &'static str) {
    match view {
        CellView::Pending => ("pending", "", ""),
        CellView::Skipped => ("skipped", "not evaluated", ""),
        CellView::Checked(Check::True) => ("true", "true", "✓"),
        CellView::Checked(Check::False) => ("false", "false", "✗"),
        CellView::Checked(Check::Unknown) => ("unknown", "unknown", "?"),
    }
}

#[derive(Clone, Debug, PartialEq)]
struct CellData {
    label: String,
    condition: String,
    is_any: bool,
    value: String,
    attr: &'static str,
    word: &'static str,
    glyph: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
struct OutData {
    label: String,
    text: String,
    tone: &'static str,
    logo: String,
}

#[derive(Clone, Debug, PartialEq)]
struct RowData {
    index: usize,
    number: usize,
    dom_id: String,
    state: RowState,
    catch_all: bool,
    note: String,
    cells: Vec<CellData>,
    outputs: Vec<OutData>,
}

#[derive(Clone, Debug, PartialEq)]
struct ChipData {
    label: String,
    value: String,
    active: bool,
}

fn row_data(
    base: &str,
    index: usize,
    rule: &Rule,
    inputs: &[InputColumn],
    outputs: &[OutputColumn],
    view: &RowView,
    request: &Request,
) -> RowData {
    let cells = inputs
        .iter()
        .zip(&view.cells)
        .map(|(input, cell)| {
            let condition = rule.condition(&input.id).unwrap_or("-").trim();
            let is_any = condition.is_empty() || condition == "-";
            let (attr, word, glyph) = cell_parts(*cell);
            CellData {
                label: input.label.clone(),
                condition: if is_any {
                    "–".to_string()
                } else {
                    condition.to_string()
                },
                is_any,
                value: value_text(request.value_of(&input.id), input.format),
                attr,
                word,
                glyph,
            }
        })
        .collect();
    let outputs = outputs
        .iter()
        .map(|column| {
            let cell = rule
                .then
                .iter()
                .find(|(id, _)| id == &column.id)
                .map(|(_, cell)| cell.clone())
                .unwrap_or_default();
            OutData {
                label: column.label.clone(),
                text: cell.text,
                tone: cell.tone.map_or("", Tone::attr),
                logo: cell.logo.unwrap_or_default(),
            }
        })
        .collect();
    RowData {
        index,
        number: index + 1,
        dom_id: format!("{base}-r-{index}"),
        state: view.state,
        catch_all: rule.is_catch_all(),
        note: rule.note.clone().unwrap_or_default(),
        cells,
        outputs,
    }
}

/// Signals the staged check writes to. Copied into each spawned run.
#[derive(Clone, Copy)]
struct Control {
    phase: Signal<Phase>,
    generation: Signal<u64>,
    announce: Signal<String>,
    pace_ms: Signal<u32>,
}

fn is_current(generation: Signal<u64>, run: u64) -> bool {
    *generation.peek() == run
}

/// True unless the viewer asked for reduced motion. With no browser nothing animates, so this is true there.
fn prefers_motion() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|window| {
                window
                    .match_media("(prefers-reduced-motion: reduce)")
                    .ok()
                    .flatten()
            })
            .is_none_or(|query| !query.matches())
    }
    #[cfg(not(target_arch = "wasm32"))]
    true
}

/// Starts a check, cancelling any run in progress. Under reduced motion the settled result is written at once.
fn begin(
    mut control: Control,
    evals: Vec<RuleEval>,
    matched: Vec<String>,
    on_decide: Option<EventHandler<Vec<String>>>,
) {
    let run = *control.generation.peek() + 1;
    control.generation.set(run);
    spawn(async move {
        if prefers_motion() {
            play(control, run, &evals).await;
        }
        if !is_current(control.generation, run) {
            return;
        }
        control.phase.set(Phase::Settled);
        control.announce.set(settled_line(&matched_numbers(&evals)));
        if let Some(handler) = on_decide {
            handler.call(matched);
        }
    });
}

/// Walks the rules in order, one announcement per rule. Each rule's pace is read when it starts, so a changed pace
/// applies from the next rule.
async fn play(mut control: Control, run: u64, evals: &[RuleEval]) {
    for (rule, eval) in evals.iter().enumerate() {
        if eval.status == RuleStatus::NotEvaluated {
            break;
        }
        if !is_current(control.generation, run) {
            return;
        }
        control.announce.set(checking_line(rule, evals.len()));
        control.phase.set(Phase::Checking {
            rule,
            revealed: 0,
            active: None,
        });
        let pace = (control.pace_ms)();
        let step = (pace / eval.cells.len().max(1) as u32).max(1);
        for (index, cell) in eval.cells.iter().enumerate() {
            let Some(check) = cell else {
                break;
            };
            control.phase.set(Phase::Checking {
                rule,
                revealed: index + 1,
                active: Some(index),
            });
            sleep(step).await;
            if !is_current(control.generation, run) {
                return;
            }
            if *check == Check::False {
                break;
            }
        }
        if eval.status == RuleStatus::Matched {
            control.announce.set(format!("Rule {} matched", rule + 1));
        }
    }
}

/// Decision table: a request is checked row by row against the rules, and the rules that match are reported.
#[component]
pub fn PolicyRuleTable(
    #[props(into)] name: String,
    inputs: Vec<InputColumn>,
    outputs: Vec<OutputColumn>,
    rules: Vec<Rule>,
    #[props(default)] hit_policy: HitPolicy,
    request: Request,
    #[props(default)] agent: Option<AgentRef>,
    #[props(default)] version: Option<String>,
    #[props(default)] history: Vec<Request>,
    #[props(default)] on_pick: Option<EventHandler<String>>,
    #[props(default)] on_decide: Option<EventHandler<Vec<String>>>,
    #[props(default = 600)] pace: u32,
    #[props(default = true)] checked_on_mount: bool,
    #[props(default)] class_name: String,
) -> Element {
    let base = use_hook(|| format!("kit-prt-{}", next_id()));
    let mut shown = use_signal(|| request.clone());
    let phase = use_signal(|| {
        if checked_on_mount {
            Phase::Settled
        } else {
            Phase::Idle
        }
    });
    let generation = use_signal(|| 0u64);
    let announce = use_signal(String::new);
    let mut pace_ms = use_signal(|| pace);
    let mut open_rule = use_signal(|| None::<usize>);
    let mut focus_rule = use_signal(|| 0usize);
    let control = Control {
        phase,
        generation,
        announce,
        pace_ms,
    };

    use_effect(use_reactive((&pace,), move |(next,)| pace_ms.set(next)));
    let effect_id = request.id.clone();
    let effect_request = request.clone();
    let effect_inputs = inputs.clone();
    let effect_rules = rules.clone();
    let effect_decide = on_decide.clone();
    use_effect(use_reactive((&effect_id,), move |(id,)| {
        if shown.peek().id == id {
            return;
        }
        shown.set(effect_request.clone());
        let evals = evaluate_rules(&effect_inputs, &effect_rules, &effect_request, hit_policy);
        let matched = matched_ids(&evals, &effect_rules);
        begin(control, evals, matched, effect_decide.clone());
    }));

    let current = shown();
    let now = phase();
    let announced = announce();
    let count = rules.len();
    let evals = evaluate_rules(&inputs, &rules, &current, hit_policy);
    let views = row_views(&evals, now);
    let rows: Vec<RowData> = rules
        .iter()
        .zip(&views)
        .enumerate()
        .map(|(index, (rule, view))| {
            row_data(&base, index, rule, &inputs, &outputs, view, &current)
        })
        .collect();
    let open = open_rule().filter(|index| *index < count);
    let open_card = open.and_then(|index| rows.get(index)).cloned();
    let card_state = open_card
        .as_ref()
        .map(|card| card.state.word().to_string())
        .unwrap_or_default();
    let card_row_id = open
        .map(|index| format!("{base}-r-{index}"))
        .unwrap_or_default();
    let card_close_id = card_row_id.clone();
    let card_id = format!("{base}-card");
    let card_title_id = format!("{base}-card-title");
    let title_id = format!("{base}-title");
    let status = status_line(now, &evals, &current.name);
    let active_column = match now {
        Phase::Checking { active, .. } => active,
        _ => None,
    };
    let running = matches!(now, Phase::Checking { .. });
    let chips: Vec<ChipData> = inputs
        .iter()
        .enumerate()
        .map(|(index, input)| ChipData {
            label: input.label.clone(),
            value: value_text(current.value_of(&input.id), input.format),
            active: active_column == Some(index),
        })
        .collect();
    let policy_code = hit_policy.code();
    let policy_label = hit_policy.label();
    let count_text = if count == 1 {
        "1 rule".to_string()
    } else {
        format!("{count} rules")
    };
    let agent_view = agent.map(|agent| (initials(&agent.name), agent.name));
    let avatar_src = current.photo.clone();
    let person_initials = initials(&current.name);
    let class = class_list("kit-prt", &class_name);
    let columns = inputs.len() + outputs.len() + 3;
    let total_weight: f64 =
        inputs.iter().map(|c| c.width).sum::<f64>() + outputs.iter().map(|c| c.width).sum::<f64>();
    let table_style = format!("--total: {total_weight};");

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section { class: "{class}", "aria-labelledby": "{title_id}",
            header { class: "kit-prt__head",
                div { class: "kit-prt__heading",
                    h2 { id: "{title_id}", class: "kit-prt__title", "{name}" }
                    if let Some(version) = version.clone() {
                        span { class: "kit-prt__version", "{version}" }
                    }
                }
                div { class: "kit-prt__meta",
                    span { class: "kit-prt__count", "{count_text}" }
                    span { class: "kit-prt__policy", "data-policy": "{policy_code}", "aria-label": "Hit policy {policy_label}", "{policy_label}" }
                    if let Some((mark, label)) = agent_view.clone() {
                        span { class: "kit-prt__agent", "data-running": running.then_some("true"),
                            span { class: "kit-prt__agent-mark", "aria-hidden": "true", "{mark}" }
                            span { class: "kit-prt__agent-name", "{label}" }
                        }
                    }
                }
            }
            section { class: "kit-prt__request", "aria-label": "Request",
                div { class: "kit-prt__person",
                    span { class: "kit-prt__avatar", "aria-hidden": "true",
                        if let Some(src) = avatar_src.clone() {
                            img { src: "{src}", alt: "" }
                        }
                        if avatar_src.is_none() {
                            "{person_initials}"
                        }
                    }
                    div { class: "kit-prt__person-text",
                        span { class: "kit-prt__person-name", "{current.name}" }
                        if let Some(source) = current.source.clone() {
                            span { class: "kit-prt__source", "{source}" }
                        }
                        if let Some(detail) = current.detail.clone() {
                            span { class: "kit-prt__detail", "{detail}" }
                        }
                    }
                }
                ul { class: "kit-prt__chips", "aria-label": "Request values",
                    for chip in chips.iter() {
                        li { key: "{chip.label}", class: "kit-prt__chip-item",
                            span { class: "kit-prt__chip", "data-active": chip.active.then_some("true"),
                                span { class: "kit-prt__chip-label", "{chip.label}" }
                                span { class: "kit-prt__chip-value", "{chip.value}" }
                            }
                        }
                    }
                }
            }
            div { class: "kit-prt__scroll",
                table { class: "kit-prt__table", style: "{table_style}",
                    caption { class: "kit-sr", "Rules for {name}" }
                    colgroup {
                        col { class: "kit-prt__col-num" }
                        for input in inputs.iter() {
                            col { class: "kit-prt__col-weight", style: "--w: {input.width};" }
                        }
                        col { class: "kit-prt__col-divider" }
                        for output in outputs.iter() {
                            col { class: "kit-prt__col-weight", style: "--w: {output.width};" }
                        }
                        col { class: "kit-prt__note-col" }
                    }
                    thead {
                        tr {
                            th { class: "kit-prt__corner", scope: "col", "aria-label": "Hit policy {policy_label}", "{policy_code}" }
                            for input in inputs.iter() {
                                th { class: "kit-prt__head-cell", scope: "col",
                                    span { class: "kit-prt__col-label", "{input.label}" }
                                    if let Some(kind) = input.column_type.clone() {
                                        span { class: "kit-prt__col-type", "{kind}" }
                                    }
                                }
                            }
                            th { class: "kit-prt__divider", scope: "col", "aria-hidden": "true" }
                            for output in outputs.iter() {
                                th { class: "kit-prt__head-cell", scope: "col", "{output.label}" }
                            }
                            th { class: "kit-prt__head-cell kit-prt__note-col", scope: "col", "Note" }
                        }
                    }
                    tbody {
                        if rows.is_empty() {
                            tr {
                                td { class: "kit-prt__empty", colspan: "{columns}", "No rules yet" }
                            }
                        }
                        for row in rows.iter() {
                            {
                                let index = row.index;
                                let row_id = row.dom_id.clone();
                                let nav_base = base.clone();
                                let is_open = open == Some(index);
                                let expanded = if is_open { "true" } else { "false" };
                                let tab = if focus_rule() == index { "0" } else { "-1" };
                                let state = row.state.attr();
                                let number = row.number;
                                let sr = format!("Rule {number}, {}", row.state.word());
                                rsx! {
                                    tr { key: "{row_id}", id: "{row_id}", class: "kit-prt__row", "data-state": "{state}",
                                        tabindex: "{tab}", "aria-expanded": "{expanded}",
                                        onfocus: move |_| focus_rule.set(index),
                                        onclick: move |_| {
                                            open_rule.set(if open_rule() == Some(index) { None } else { Some(index) });
                                            focus_rule.set(index);
                                        },
                                        onkeydown: move |event: KeyboardEvent| {
                                            let key = event.key();
                                            if key == Key::Escape && open_rule() == Some(index) {
                                                event.prevent_default();
                                                open_rule.set(None);
                                            } else if key == Key::Enter || matches!(key, Key::Character(ref c) if c == " ") {
                                                event.prevent_default();
                                                open_rule.set(if open_rule() == Some(index) { None } else { Some(index) });
                                            } else if let Some(next) = step_focus(index, count, &key) {
                                                event.prevent_default();
                                                focus_rule.set(next);
                                                focus_id(&format!("{nav_base}-r-{next}"));
                                            }
                                        },
                                        th { class: "kit-prt__num", scope: "row",
                                            span { "aria-hidden": "true", "{number}" }
                                            span { class: "kit-sr", "{sr}" }
                                            if row.catch_all {
                                                span { class: "kit-prt__tag", "catch-all" }
                                            }
                                        }
                                        for cell in row.cells.iter() {
                                            td { class: "kit-prt__cell", "data-check": "{cell.attr}",
                                                span { class: "kit-prt__cond", "{cell.condition}" }
                                                if cell.is_any {
                                                    span { class: "kit-sr", "any" }
                                                }
                                                if !cell.word.is_empty() {
                                                    span { class: "kit-prt__check",
                                                        span { "aria-hidden": "true", "{cell.glyph}" }
                                                        span { "{cell.word}" }
                                                    }
                                                }
                                            }
                                        }
                                        td { class: "kit-prt__divider", "aria-hidden": "true" }
                                        for out in row.outputs.iter() {
                                            td { class: "kit-prt__out",
                                                if !out.logo.is_empty() {
                                                    span { class: "kit-prt__logo", "aria-hidden": "true", "{out.logo}" }
                                                }
                                                if out.tone.is_empty() {
                                                    span { "{out.text}" }
                                                }
                                                if !out.tone.is_empty() {
                                                    span { class: "kit-prt__badge", "data-tone": "{out.tone}", "{out.text}" }
                                                }
                                            }
                                        }
                                        td { class: "kit-prt__note-col kit-prt__note", "{row.note}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(card) = open_card.clone() {
                section { class: "kit-prt__card", id: "{card_id}", "aria-labelledby": "{card_title_id}",
                    onkeydown: move |event: KeyboardEvent| {
                        if event.key() == Key::Escape {
                            event.prevent_default();
                            open_rule.set(None);
                            focus_id(&card_row_id);
                        }
                    },
                    header { class: "kit-prt__card-head",
                        h3 { id: "{card_title_id}", class: "kit-prt__card-title", "Rule {card.number}" }
                        span { class: "kit-prt__card-state", "{card_state}" }
                    }
                    if !card.note.is_empty() {
                        p { class: "kit-prt__card-note", "{card.note}" }
                    }
                    dl { class: "kit-prt__card-list",
                        for cell in card.cells.iter() {
                            div { key: "{cell.label}", class: "kit-prt__card-item", "data-check": "{cell.attr}",
                                dt { "{cell.label}" }
                                dd {
                                    span { class: "kit-prt__cond", "{cell.condition}" }
                                    span { class: "kit-prt__card-value", "request: {cell.value}" }
                                    if !cell.word.is_empty() {
                                        span { class: "kit-prt__check", "{cell.word}" }
                                    }
                                }
                            }
                        }
                        for out in card.outputs.iter() {
                            div { key: "{out.label}", class: "kit-prt__card-item",
                                dt { "{out.label}" }
                                dd { "{out.text}" }
                            }
                        }
                    }
                    button {
                        r#type: "button",
                        class: "kit-prt__close",
                        onclick: move |_| {
                            open_rule.set(None);
                            focus_id(&card_close_id);
                        },
                        "Close"
                    }
                }
            }
            footer { class: "kit-prt__foot",
                p { class: "kit-prt__status", "{status}" }
                div { class: "kit-sr", "aria-live": "polite", "{announced}" }
                section { class: "kit-prt__history", "aria-label": "Recent requests",
                    ul { class: "kit-prt__faces",
                        for face in history.iter() {
                            {
                                let face_id = face.id.clone();
                                let picked = face.clone();
                                let current_mark = (face.id == current.id).then_some("true");
                                let face_initials = initials(&face.name);
                                let face_name = face.name.clone();
                                let face_detail = face.detail.clone().unwrap_or_default();
                                let pick_inputs = inputs.clone();
                                let pick_rules = rules.clone();
                                let pick_decide = on_decide.clone();
                                let pick_handler = on_pick.clone();
                                rsx! {
                                    li { key: "{face_id}", class: "kit-prt__face-item",
                                        button {
                                            r#type: "button",
                                            class: "kit-prt__face",
                                            "data-current": current_mark,
                                            "aria-current": current_mark,
                                            onclick: move |_| {
                                                if let Some(handler) = pick_handler.as_ref() {
                                                    handler.call(picked.id.clone());
                                                }
                                                if shown.peek().id == picked.id {
                                                    return;
                                                }
                                                shown.set(picked.clone());
                                                let evals = evaluate_rules(&pick_inputs, &pick_rules, &picked, hit_policy);
                                                let matched = matched_ids(&evals, &pick_rules);
                                                begin(control, evals, matched, pick_decide.clone());
                                            },
                                            span { class: "kit-prt__avatar", "aria-hidden": "true", "{face_initials}" }
                                            span { class: "kit-prt__face-name", "{face_name}" }
                                            span { class: "kit-prt__face-detail", "{face_detail}" }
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
