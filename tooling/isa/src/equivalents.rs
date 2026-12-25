//! `docs/design-system/equivalents.md`: which root serves the same intent in
//! each crate (006, "Equivalents and coverage"). The table is hand-kept; this
//! module reads it and resolves every name to a key, so a renamed or demoted
//! component fails the index instead of silently leaving its row.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::index::{Component, Fallible, Intent, Mode};

pub const EQUIVALENTS: &str = "docs/design-system/equivalents.md";
pub const UNMAPPED_RATCHET: &str = "tooling/isa/unmapped-ratchet.txt";

/// The table's columns after `intent`, in tier order.
pub const COLUMNS: [&str; 4] = ["rv2-ui", "rv2-kit", "rv2-shadcn", "rv2-affect"];

/// One intent and the keys of its roots, per column.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub intent: String,
    pub cells: [Vec<String>; 4],
}

impl Row {
    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.cells.iter().flatten()
    }
}

pub struct Equivalents;

impl Equivalents {
    /// The rows of the table in `text`, each name resolved against
    /// `components`. A bare name resolves to the one root of that name in
    /// the column's crate; `module::Name` picks among several. In `Strict`
    /// an unknown name, a part, an ambiguous name or an rv2-ui intent that
    /// is not the 003 intent fails, naming the row; in `Lenient` the name is
    /// dropped, so a fork that removed a component still builds.
    pub fn parse(
        text: &str,
        components: &[&Component],
        intents: &[Intent],
        mode: Mode,
    ) -> Fallible<Vec<Row>> {
        let mut rows = Vec::new();
        let mut problems = Vec::new();
        let lines = text
            .lines()
            .skip_while(|l| !l.trim_start().starts_with("| intent"))
            .take_while(|l| l.trim_start().starts_with('|'))
            .skip(2);
        for line in lines {
            let cells: Vec<&str> = line
                .trim()
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            let [intent, rest @ ..] = cells.as_slice() else {
                continue;
            };
            if rest.len() != COLUMNS.len() {
                problems.push(format!(
                    "row \"{intent}\" has {} cells, not {}",
                    rest.len(),
                    COLUMNS.len()
                ));
                continue;
            }
            let mut row = Row {
                intent: (*intent).to_string(),
                cells: Default::default(),
            };
            for (column, cell) in rest.iter().enumerate() {
                for name in names(cell) {
                    match resolve(components, COLUMNS[column], name) {
                        Ok(key) => row.cells[column].push(key),
                        Err(why) => problems.push(format!(
                            "row \"{intent}\", {} `{name}`: {why}",
                            COLUMNS[column]
                        )),
                    }
                }
            }
            if names(rest[0]).next().is_some() && !intents.iter().any(|i| i.intent == *intent) {
                problems.push(format!(
                    "row \"{intent}\" fills rv2-ui, so its intent must be one of the 003 \
                     Instructions table's intents"
                ));
            }
            rows.push(row);
        }
        if mode == Mode::Strict && !problems.is_empty() {
            return Err(format!(
                "{EQUIVALENTS} does not resolve:\n  {}\n         fix the row",
                problems.join("\n  ")
            )
            .into());
        }
        Ok(rows)
    }
}

fn names(cell: &str) -> impl Iterator<Item = &str> {
    cell.split(',')
        .map(str::trim)
        .filter(|n| !n.is_empty() && *n != "—" && *n != "-")
}

fn resolve(components: &[&Component], krate: &str, name: &str) -> Result<String, String> {
    let (module, bare) = match name.rsplit_once("::") {
        Some((module, bare)) => (Some(module), bare),
        None => (None, name),
    };
    let named: Vec<&&Component> = components
        .iter()
        .filter(|c| c.crate_name == krate && c.name == bare)
        .filter(|c| module.is_none_or(|m| c.module == m || c.module.ends_with(&format!("::{m}"))))
        .collect();
    match named.as_slice() {
        [] => Err(format!("{krate} has no such component")),
        [one] if one.root.is_some() => Err(format!(
            "a part of `{}`; name the root",
            one.root.as_deref().unwrap_or_default()
        )),
        [one] => Ok(one.key.clone()),
        many => Err(format!(
            "ambiguous, write one of {}",
            many.iter()
                .map(|c| format!("{}::{}", c.module, c.name))
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// Per crate, the roots no row names. `rv2-ui` counts only instructions:
/// its motion showcase (UI9) is not composed from, so it has no row.
pub fn unmapped<'a>(
    components: impl Iterator<Item = &'a Component>,
    rows: &[Row],
) -> BTreeMap<String, Vec<&'a Component>> {
    let mapped: std::collections::HashSet<&str> = rows
        .iter()
        .flat_map(Row::keys)
        .map(String::as_str)
        .collect();
    let mut out: BTreeMap<String, Vec<&Component>> = BTreeMap::new();
    for c in components {
        if c.root.is_some() || (c.crate_name == COLUMNS[0] && !c.in_isa) {
            continue;
        }
        let entry = out.entry(c.crate_name.clone()).or_default();
        if !mapped.contains(c.key.as_str()) {
            entry.push(c);
        }
    }
    out
}
