use super::*;

/// Unique per component instance: the `uid` prefixes every item id.
pub(super) fn item_dom(uid: usize, id: &str) -> String {
    let slug: String = id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    format!("kit-afb-{uid}-{slug}")
}

pub(super) fn entry_id(entry: &FinderEntry) -> &str {
    match entry {
        FinderEntry::Agent(a) => &a.id,
        FinderEntry::File(f) => &f.id,
    }
}

pub(super) fn entry_name(entry: &FinderEntry) -> &str {
    match entry {
        FinderEntry::Agent(a) => &a.name,
        FinderEntry::File(f) => &f.name,
    }
}

/// Subagents first, then documents; each group keeps its given order.
pub(super) fn ordered(mut entries: Vec<FinderEntry>) -> Vec<FinderEntry> {
    entries.sort_by_key(|e| !matches!(e, FinderEntry::Agent(_)));
    entries
}

/// The children of the folder at `path`; empty when the path does not resolve.
pub(super) fn children_at(top: &[FinderEntry], path: &[String]) -> Vec<FinderEntry> {
    let mut current: &[FinderEntry] = top;
    for id in path {
        let next = current.iter().find_map(|e| match e {
            FinderEntry::Agent(a) if a.id == *id => Some(a),
            _ => None,
        });
        match next {
            Some(agent) => current = &agent.children,
            None => return Vec::new(),
        }
    }
    current.to_vec()
}

/// The folder at `path`, or None at the top level.
pub(super) fn folder_at(top: &[FinderEntry], path: &[String]) -> Option<FinderAgent> {
    let (last, parent) = path.split_last()?;
    children_at(top, parent).into_iter().find_map(|e| match e {
        FinderEntry::Agent(a) if a.id == *last => Some(a),
        _ => None,
    })
}

pub(super) fn find_entry(top: &[FinderEntry], path: &[String], id: &str) -> Option<FinderEntry> {
    children_at(top, path)
        .into_iter()
        .find(|e| entry_id(e) == id)
}

/// Case-insensitive substring match on the name; an empty query matches everything.
pub(super) fn matches_query(name: &str, query: &str) -> bool {
    query.is_empty() || name.to_lowercase().contains(&query.to_lowercase())
}

/// Status shown as a tag. Idle shows none, and a file shows a tag only when it failed.
pub(super) fn shown_status(status: Option<FinderStatus>) -> Option<FinderStatus> {
    status.filter(|s| *s != FinderStatus::Idle)
}

pub(super) fn tag_of(entry: &FinderEntry) -> Option<FinderStatus> {
    match entry {
        FinderEntry::Agent(a) => shown_status(a.status),
        FinderEntry::File(f) => f.failed.then_some(FinderStatus::Failed),
    }
}

pub(super) fn outcome(file: &FinderFile) -> &'static str {
    if file.failed { "Failed" } else { "Succeeded" }
}

/// Index into `rows` of the focus, else of the selection, else 0.
pub(super) fn current_index(
    rows: &[Row],
    focus: &Option<String>,
    selected: &Option<Pick>,
) -> usize {
    let at = |id: &str| rows.iter().position(|r| r.id == id);
    focus
        .as_deref()
        .and_then(at)
        .or_else(|| selected.as_ref().and_then(|p| at(&p.id)))
        .unwrap_or(0)
}

/// Default icon cell for an index, filled row by row.
pub(super) fn grid_at(index: usize, cols: usize) -> (f64, f64) {
    let cols = cols.max(1);
    (
        PAD + (index % cols) as f64 * CELL_W,
        PAD + (index / cols) as f64 * CELL_H,
    )
}

pub(super) fn place(
    arranged: &[Placed],
    path: &[String],
    id: &str,
    index: usize,
    cols: usize,
) -> (f64, f64) {
    arranged
        .iter()
        .find(|p| p.folder.as_slice() == path && p.id == id)
        .map_or_else(|| grid_at(index, cols), |p| (p.x, p.y))
}

/// Columns of the icon grid: the measured width, or every item in one row before measuring.
pub(super) fn columns(width: Option<f64>, items: usize) -> usize {
    match width {
        Some(w) => (((w - 2.0 * PAD) / CELL_W).floor().max(1.0)) as usize,
        None => items.max(1),
    }
}

pub(super) fn push_rows(
    entries: &[FinderEntry],
    depth: usize,
    parent: Option<&str>,
    expanded: &[String],
    out: &mut Vec<Row>,
) {
    for entry in entries {
        let id = entry_id(entry).to_string();
        let open = match entry {
            FinderEntry::Agent(a) => expanded.contains(&id) && !a.children.is_empty(),
            FinderEntry::File(_) => false,
        };
        out.push(Row {
            id: id.clone(),
            depth,
            parent: parent.map(str::to_string),
            entry: entry.clone(),
            open,
        });
        if let (true, FinderEntry::Agent(a)) = (open, entry) {
            push_rows(
                &ordered(a.children.clone()),
                depth + 1,
                Some(id.as_str()),
                expanded,
                out,
            );
        }
    }
}

/// Context-menu actions: lifecycle follows the folder's status.
pub(super) fn menu_actions(entry: &FinderEntry) -> Vec<FinderAction> {
    match entry {
        FinderEntry::Agent(a) => {
            let lifecycle = match a.status {
                Some(FinderStatus::Running) => FinderAction::Pause,
                Some(FinderStatus::Failed | FinderStatus::Done) => FinderAction::Restart,
                _ => FinderAction::Start,
            };
            vec![
                FinderAction::Open,
                FinderAction::Info,
                lifecycle,
                FinderAction::Duplicate,
            ]
        }
        FinderEntry::File(_) => vec![
            FinderAction::Open,
            FinderAction::QuickLook,
            FinderAction::Info,
        ],
    }
}

pub(super) fn is_space(key: &Key) -> bool {
    matches!(key, Key::Character(c) if c.as_str() == " ")
}

pub(super) fn progress_bar(a: &FinderAgent) -> Bar {
    if a.status != Some(FinderStatus::Running) {
        return Bar::Hidden;
    }
    match a.progress {
        Some(p) => Bar::Value((p.clamp(0.0, 1.0) * 100.0).round() as u32),
        None => Bar::Shimmer,
    }
}

pub(super) fn view_of(
    row: &Row,
    (x, y): (f64, f64),
    selected: Option<&str>,
    focused: Option<&str>,
    root: &str,
) -> View {
    let entry = &row.entry;
    let file = matches!(entry, FinderEntry::File(_));
    let tag = tag_of(entry).map(FinderStatus::word);
    let (status_text, model, tokens, size, bar, logo, expandable) = match entry {
        FinderEntry::Agent(a) => (
            tag.unwrap_or("").to_string(),
            a.model.clone().unwrap_or_default(),
            a.tokens.map(format_count).unwrap_or_default(),
            String::new(),
            progress_bar(a),
            a.logo.clone(),
            !a.children.is_empty(),
        ),
        FinderEntry::File(f) => (
            outcome(f).to_string(),
            f.tool.clone().unwrap_or_default(),
            String::new(),
            f.size.map(format_size).unwrap_or_default(),
            Bar::Hidden,
            f.logo.clone(),
            false,
        ),
    };
    View {
        id: row.id.clone(),
        dom: format!(
            "{root}-{}",
            row.id.replace(|c: char| !c.is_ascii_alphanumeric(), "-")
        ),
        name: entry_name(entry).to_string(),
        label: label_of(entry),
        file,
        tag,
        status_text,
        model,
        tokens,
        size,
        bar,
        depth: row.depth,
        open: row.open,
        expandable,
        x,
        y,
        selected: selected == Some(row.id.as_str()),
        focused: focused == Some(row.id.as_str()),
        logo,
    }
}

pub(super) fn label_of(entry: &FinderEntry) -> String {
    match entry {
        FinderEntry::Agent(a) => {
            let (subs, docs) = counts(&a.children);
            let mut parts = vec![a.name.clone()];
            if let Some(status) = shown_status(a.status) {
                parts.push(status.word().to_string());
            }
            parts.push(plural(subs, "subagent", "subagents"));
            parts.push(plural(docs, "document", "documents"));
            parts.join(", ")
        }
        FinderEntry::File(f) => {
            let kind = f.kind.clone().unwrap_or_else(|| "document".to_string());
            format!("{}, {kind}, {}", f.name, outcome(f))
        }
    }
}

/// Subagent count and document count of a folder's children.
pub(super) fn counts(children: &[FinderEntry]) -> (usize, usize) {
    children.iter().fold((0, 0), |(subs, docs), e| match e {
        FinderEntry::Agent(_) => (subs + 1, docs),
        FinderEntry::File(_) => (subs, docs + 1),
    })
}

pub(super) fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

pub(super) fn summary_text(entry: &FinderEntry) -> String {
    match entry {
        FinderEntry::Agent(a) => a.task.clone().unwrap_or_else(|| {
            let (subs, docs) = counts(&a.children);
            format!(
                "{}, {}",
                plural(subs, "subagent", "subagents"),
                plural(docs, "document", "documents")
            )
        }),
        FinderEntry::File(f) => f.detail.clone().unwrap_or_else(|| outcome(f).to_string()),
    }
}

/// The information block of the details pane: only the fields the entry carries.
pub(super) fn info_rows(entry: &FinderEntry) -> Vec<(&'static str, String)> {
    let mut rows = Vec::new();
    match entry {
        FinderEntry::Agent(a) => {
            if let Some(status) = a.status {
                rows.push(("Status", status.word().to_string()));
            }
            if let Some(model) = &a.model {
                rows.push(("Model", model.clone()));
            }
            if let Some(tokens) = a.tokens {
                rows.push(("Tokens", format_count(tokens)));
            }
            if let Some(cost) = a.cost {
                rows.push(("Cost", format_usd(cost)));
            }
            if let Some(updated) = &a.updated {
                rows.push(("Updated", updated.clone()));
            }
        }
        FinderEntry::File(f) => {
            rows.push(("Outcome", outcome(f).to_string()));
            if let Some(tool) = &f.tool {
                rows.push(("Tool", tool.clone()));
            }
            if let Some(duration) = f.duration {
                rows.push(("Duration", format_seconds(duration)));
            }
            if let Some(size) = f.size {
                rows.push(("Size", format_size(size)));
            }
            if let Some(updated) = &f.updated {
                rows.push(("Updated", updated.clone()));
            }
        }
    }
    rows
}

/// Digits grouped in thousands: 51954 reads "51,954".
pub fn format_count(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Bytes as "212 KB" or "1.4 MB".
pub fn format_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{} KB", (bytes as f64 / 1024.0).round() as u64)
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

/// Seconds as "1.4 s", or "2 min 5 s" from a minute.
pub fn format_seconds(seconds: f64) -> String {
    if seconds < 60.0 {
        format!("{seconds:.1} s")
    } else {
        let whole = seconds.round() as u64;
        format!("{} min {} s", whole / 60, whole % 60)
    }
}
