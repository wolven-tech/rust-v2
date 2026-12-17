//! The decision queue model: requests, answers and the rich-text runs of the document view, as
//! pure functions the component and the tests share.

use std::collections::BTreeMap;

use crate::components::sheet_grid::{Column, ColumnKind, GridRow};

/// How long the confirmation mark shows after a send, in milliseconds.
pub const CONFIRM_MS: u32 = 450;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestKind {
    Decision,
    Pick,
    Approval,
    Question,
}

impl RequestKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Decision => "Decision",
            Self::Pick => "Pick",
            Self::Approval => "Approval",
            Self::Question => "Question",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RequestOption {
    pub id: String,
    pub entry_title: String,
    pub summary: Option<String>,
    pub is_recommended: bool,
    pub advantages: Vec<String>,
    pub drawbacks: Vec<String>,
    pub preview_text: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fact {
    pub entry_label: String,
    pub entry_value: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AnswerRecord {
    pub answer_text: String,
    pub answered_at: String,
    pub entry_label: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub id: String,
    pub request_kind: RequestKind,
    pub question_text: String,
    pub context_text: Option<String>,
    pub task_name: String,
    pub asked_at: String,
    pub is_unread: bool,
    pub option_list: Vec<RequestOption>,
    pub fact_rows: Vec<Fact>,
    pub suggested_answers: Vec<String>,
    pub answer_record: Option<AnswerRecord>,
}

/// What the person sent: an option, typed text, or a decision on an approval.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnswerValue {
    Option { option_id: String },
    Text { free_text: String },
    Approve,
    Decline,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TaskStep {
    pub label: String,
    pub done: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TaskDetail {
    pub goal: Option<String>,
    pub project_name: Option<String>,
    pub task_state: Option<String>,
    pub step_list: Vec<TaskStep>,
    pub artifact_names: Vec<String>,
}

/// What a paragraph is. Line starts set it: `- ` or `* ` a bullet, `1. ` numbered, `[ ] ` a checklist item, `# ` a heading.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ParagraphKind {
    #[default]
    Plain,
    Bullet,
    Numbered,
    Checklist {
        done: bool,
    },
    Heading,
}

/// A stretch of text that shares one set of inline marks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    /// An `http://` or `https://` address the text links to.
    pub link: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Paragraph {
    pub kind: ParagraphKind,
    pub runs: Vec<Run>,
}

/// An inline mark a selection toggles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Bold,
    Italic,
    Underline,
}

impl Paragraph {
    /// A plain paragraph holding one unmarked run.
    pub fn plain(text: &str) -> Self {
        Self {
            kind: ParagraphKind::Plain,
            runs: vec![Run {
                text: text.to_string(),
                ..Run::default()
            }],
        }
    }

    pub fn text(&self) -> String {
        paragraph_text(&self.runs)
    }
}

/// The paragraph's characters, without marks.
pub fn paragraph_text(runs: &[Run]) -> String {
    runs.iter().map(|run| run.text.as_str()).collect()
}

pub(super) fn run_chars(runs: &[Run]) -> usize {
    runs.iter().map(|run| run.text.chars().count()).sum()
}

pub(super) fn mark_on(run: &Run, mark: Mark) -> bool {
    match mark {
        Mark::Bold => run.bold,
        Mark::Italic => run.italic,
        Mark::Underline => run.underline,
    }
}

pub(super) fn set_mark(run: &mut Run, mark: Mark, on: bool) {
    match mark {
        Mark::Bold => run.bold = on,
        Mark::Italic => run.italic = on,
        Mark::Underline => run.underline = on,
    }
}

pub(super) fn same_marks(a: &Run, b: &Run) -> bool {
    a.bold == b.bold && a.italic == b.italic && a.underline == b.underline && a.link == b.link
}

/// Drops empty runs and joins neighbours that share their marks, so each text has one canonical run split.
pub fn normalise_runs(runs: &[Run]) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for run in runs.iter().filter(|run| !run.text.is_empty()) {
        match out.last_mut() {
            Some(last) if same_marks(last, run) => last.text.push_str(&run.text),
            _ => out.push(run.clone()),
        }
    }
    out
}

/// Splits runs at character offset `at`: the first part holds the first `at` characters.
pub fn split_runs(runs: &[Run], at: usize) -> (Vec<Run>, Vec<Run>) {
    let mut left = Vec::new();
    let mut right = Vec::new();
    let mut seen = 0;
    for run in runs {
        let start = seen;
        seen += run.text.chars().count();
        if seen <= at {
            left.push(run.clone());
        } else if start >= at {
            right.push(run.clone());
        } else {
            let cut = at - start;
            left.push(Run {
                text: run.text.chars().take(cut).collect(),
                ..run.clone()
            });
            right.push(Run {
                text: run.text.chars().skip(cut).collect(),
                ..run.clone()
            });
        }
    }
    (normalise_runs(&left), normalise_runs(&right))
}

/// Toggles a mark over `start..end`: off when every character already has it, on otherwise.
pub fn toggle_mark(runs: &[Run], start: usize, end: usize, mark: Mark) -> Vec<Run> {
    let end_clamped = end.min(run_chars(runs));
    if start >= end_clamped {
        return normalise_runs(runs);
    }
    let (left, rest) = split_runs(runs, start);
    let (mut mid, right) = split_runs(&rest, end_clamped - start);
    let on = !mid.iter().all(|run| mark_on(run, mark));
    for run in mid.iter_mut() {
        set_mark(run, mark, on);
    }
    normalise_runs(&[left, mid, right].concat())
}

/// Sets (or with `None`, clears) the link over `start..end`.
pub fn set_link(runs: &[Run], start: usize, end: usize, link: Option<String>) -> Vec<Run> {
    let end = end.min(run_chars(runs));
    if start >= end {
        return normalise_runs(runs);
    }
    let (left, rest) = split_runs(runs, start);
    let (mut mid, right) = split_runs(&rest, end - start);
    for run in mid.iter_mut() {
        run.link = link.clone();
    }
    normalise_runs(&[left, mid, right].concat())
}

/// A line start typed at the front of a plain paragraph: the kind it becomes and how many characters it removes.
pub fn line_start(paragraph: &Paragraph) -> Option<(ParagraphKind, usize)> {
    if paragraph.kind != ParagraphKind::Plain {
        return None;
    }
    let text = paragraph.text();
    if text.starts_with("- ") || text.starts_with("* ") {
        return Some((ParagraphKind::Bullet, 2));
    }
    if text.starts_with("# ") {
        return Some((ParagraphKind::Heading, 2));
    }
    if text.starts_with("[ ] ") {
        return Some((ParagraphKind::Checklist { done: false }, 4));
    }
    let digits = text.chars().take_while(|c| c.is_ascii_digit()).count();
    let marker: String = text.chars().skip(digits).take(2).collect();
    (digits > 0 && marker == ". ").then_some((ParagraphKind::Numbered, digits + 2))
}

/// Splits a paragraph at character offset `at` for Enter. The new paragraph keeps a list or checklist kind.
pub fn split_paragraph(paragraph: &Paragraph, at: usize) -> (Paragraph, Paragraph) {
    let (left, right) = split_runs(&paragraph.runs, at);
    let next_kind = match paragraph.kind {
        ParagraphKind::Bullet => ParagraphKind::Bullet,
        ParagraphKind::Numbered => ParagraphKind::Numbered,
        ParagraphKind::Checklist { .. } => ParagraphKind::Checklist { done: false },
        ParagraphKind::Plain | ParagraphKind::Heading => ParagraphKind::Plain,
    };
    (
        Paragraph {
            kind: paragraph.kind,
            runs: left,
        },
        Paragraph {
            kind: next_kind,
            runs: right,
        },
    )
}

/// The number each paragraph shows: consecutive numbered paragraphs count from 1, others are 0.
pub fn numbers(paragraphs: &[Paragraph]) -> Vec<usize> {
    let mut count = 0;
    paragraphs
        .iter()
        .map(|p| {
            if p.kind == ParagraphKind::Numbered {
                count += 1;
                count
            } else {
                count = 0;
                0
            }
        })
        .collect()
}

/// Escapes the five characters that matter in markup text and attribute values.
pub fn html_escape(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '&' => "&amp;".to_string(),
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '"' => "&quot;".to_string(),
            '\'' => "&#39;".to_string(),
            other => other.to_string(),
        })
        .collect()
}

pub(super) fn flag(on: bool) -> &'static str {
    if on { "1" } else { "0" }
}

/// Markup for a paragraph's runs, one `span` per run with its marks as data attributes. Built from the model with
/// every value escaped; the DOM is never read back into markup, only into runs.
pub fn runs_html(runs: &[Run]) -> String {
    runs.iter()
        .map(|run| {
            let href = run
                .link
                .as_deref()
                .map(|link| format!(" data-href=\"{}\"", html_escape(link)))
                .unwrap_or_default();
            format!(
                "<span data-run data-b=\"{}\" data-i=\"{}\" data-u=\"{}\"{href}>{}</span>",
                flag(run.bold),
                flag(run.italic),
                flag(run.underline),
                html_escape(&run.text)
            )
        })
        .collect()
}

/// Reads the message the DOM sends back: the selection's start and end in characters, then one run per field group,
/// each as `flags US text US link` with the groups separated by RS.
pub fn parse_readback(message: &str) -> Option<(usize, usize, Vec<Run>)> {
    let mut parts = message.split('\u{1e}');
    let start = parts.next()?.parse().ok()?;
    let end = parts.next()?.parse().ok()?;
    let mut runs = Vec::new();
    for part in parts {
        let mut fields = part.splitn(3, '\u{1f}');
        let flags = fields.next()?;
        let text = fields.next()?;
        let link = fields.next().unwrap_or("");
        runs.push(Run {
            text: text.to_string(),
            bold: flags.contains('b'),
            italic: flags.contains('i'),
            underline: flags.contains('u'),
            link: (!link.is_empty()).then(|| link.to_string()),
        });
    }
    Some((start, end, normalise_runs(&runs)))
}

/// A link address the selection may carry: `http://` or `https://` only, so no script URL reaches an anchor.
pub fn normalise_link(input: &str) -> Option<String> {
    let trimmed = input.trim();
    let web = trimmed.starts_with("https://") || trimmed.starts_with("http://");
    (web && trimmed.len() > "https://".len()).then(|| trimmed.to_string())
}

#[derive(Clone, Debug, PartialEq)]
pub enum Artifact {
    Document {
        paragraphs: Vec<Paragraph>,
    },
    Sheet {
        columns: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    Folder {
        items: Vec<String>,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Open,
    Done,
}

/// The item after `current` in `len` items, moving by `step` (+1 or -1), clamped at both ends.
pub fn step_index(len: usize, current: usize, step: isize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let next = current as isize + step;
    Some(next.clamp(0, len as isize - 1) as usize)
}

/// Moves an id to the end of the open order (Later).
pub fn move_to_end(order: &[String], id: &str) -> Vec<String> {
    let mut next: Vec<String> = order.iter().filter(|x| x.as_str() != id).cloned().collect();
    if order.iter().any(|x| x == id) {
        next.push(id.to_string());
    }
    next
}

/// Moves an id to the top of the open order (Reopen).
pub fn move_to_top(order: &[String], id: &str) -> Vec<String> {
    let mut next: Vec<String> = vec![id.to_string()];
    next.extend(order.iter().filter(|x| x.as_str() != id).cloned());
    next
}

/// The option a number key picks: `1` is the first option. None when the key is out of range.
pub fn option_for_digit(digit: char, count: usize) -> Option<usize> {
    let n = digit.to_digit(10)? as usize;
    (n >= 1 && n <= count).then(|| n - 1)
}

/// The answer a request sends for the chosen option, typed text, or approval choice.
pub fn answer_for(
    kind: RequestKind,
    option_id: Option<&str>,
    text: &str,
    approve: Option<bool>,
) -> Option<AnswerValue> {
    match kind {
        RequestKind::Decision | RequestKind::Pick => option_id.map(|id| AnswerValue::Option {
            option_id: id.to_string(),
        }),
        RequestKind::Approval => approve.map(|ok| {
            if ok {
                AnswerValue::Approve
            } else {
                AnswerValue::Decline
            }
        }),
        RequestKind::Question => (!text.trim().is_empty()).then(|| AnswerValue::Text {
            free_text: text.trim().to_string(),
        }),
    }
}

/// A row's full accessible name: kind, question, task, age and unread state.
pub fn row_label(r: &Request) -> String {
    let unread = if r.is_unread { ", unread" } else { "" };
    format!(
        "{}, {}, {}, {}{unread}",
        r.request_kind.label(),
        r.question_text,
        r.task_name,
        r.asked_at
    )
}

pub(super) fn sheet_from(columns: &[String], rows: &[Vec<String>]) -> (Vec<Column>, Vec<GridRow>) {
    let cols: Vec<Column> = columns
        .iter()
        .enumerate()
        .map(|(i, label)| Column::new(&format!("c{i}"), label, ColumnKind::Text))
        .collect();
    let grid: Vec<GridRow> = rows
        .iter()
        .enumerate()
        .map(|(r, cells)| GridRow {
            row_id: format!("r{r}"),
            row_logo: None,
            values: cells
                .iter()
                .enumerate()
                .map(|(c, v)| (format!("c{c}"), v.clone()))
                .collect::<BTreeMap<_, _>>(),
        })
        .collect();
    (cols, grid)
}
