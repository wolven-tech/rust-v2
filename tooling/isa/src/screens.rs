//! `rv2-isa screens --check`: `docs/design/SCREENS.md` names, per routed
//! page, the prebuilt roots it mounts (006, "the SCREENS.md gate").
//!
//! Bet-ritual stage 6 was meant to produce this file, and none of the eight
//! bets before the gate had one. It is required: deleting it fails the gate
//! rather than turning it off.
//!
//! Rows for `iOS` and `Android` describe native screens, which have no
//! `Routable` enum to check against, so only their keys and the prebuilt rule
//! are checked. A Dioxus mobile app under `apps/mobile` is an app like any
//! other and its rows use the surface `mobile`.

use std::collections::BTreeMap;

use crate::compose::{self, AppPages, Finding, WAIVER_KINDS};
use crate::library::Library;

pub const SCREENS: &str = "docs/design/SCREENS.md";
pub const KEYS_COLUMN: &str = "Index keys";
pub const MOBILE_SURFACES: &[&str] = &["iOS", "Android"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The 1-based line in SCREENS.md.
    pub line: usize,
    pub surface: String,
    pub route: String,
    /// The Index keys cell, split on commas, backticks removed.
    pub keys: Vec<String>,
}

impl Row {
    /// `waived: <kind>` when that is the whole cell.
    pub fn waived(&self) -> Option<&str> {
        match self.keys.as_slice() {
            [only] => only.strip_prefix("waived:").map(str::trim),
            _ => None,
        }
    }
}

/// The rows of the first table whose header has `Surface`, `Route` and
/// `Index keys` columns.
pub fn rows(text: &str) -> Result<Vec<Row>, String> {
    let mut header: Option<(usize, usize, usize)> = None;
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if !line.starts_with('|') {
            if header.is_some() && !out.is_empty() {
                break;
            }
            continue;
        }
        let cells: Vec<String> = line
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim().to_string())
            .collect();
        let Some((surface, route, keys)) = header else {
            let at = |name: &str| cells.iter().position(|c| c == name);
            if let (Some(s), Some(r), Some(k)) = (at("Surface"), at("Route"), at(KEYS_COLUMN)) {
                header = Some((s, r, k));
            }
            continue;
        };
        if cells
            .iter()
            .all(|c| c.chars().all(|ch| matches!(ch, '-' | ':' | ' ')))
        {
            continue;
        }
        let cell = |i: usize| cells.get(i).cloned().unwrap_or_default();
        out.push(Row {
            line: n + 1,
            surface: cell(surface),
            route: cell(route).trim_matches('`').to_string(),
            keys: cell(keys)
                .split(',')
                .map(|k| k.trim().trim_matches('`').trim().to_string())
                .filter(|k| !k.is_empty())
                .collect(),
        });
    }
    if header.is_none() {
        return Err(format!(
            "{SCREENS} has no table with Surface, Route and `{KEYS_COLUMN}` columns"
        ));
    }
    Ok(out)
}

/// The Library component a key names: a key, or a bare or
/// `<crate>::<Name>` name.
fn resolve<'a>(library: &'a Library, key: &str) -> Option<&'a crate::index::Component> {
    library.component(key).or_else(|| library.pick(key))
}

fn finding(row: &Row, condition: String) -> Finding {
    Finding {
        app: String::new(),
        route: String::new(),
        page: String::new(),
        condition: format!(
            "{SCREENS}:{} ({} {}): {condition}",
            row.line, row.surface, row.route
        ),
        candidates: Vec::new(),
    }
}

/// The row-level rules alone (`--plan`): keys resolve, the surface is known,
/// and the row carries a prebuilt key or exactly `waived: <kind>`. `apps` is
/// what each surface may name; route existence is not checked.
pub fn check_rows(rows: &[Row], library: &Library, app_dirs: &[String]) -> Vec<Finding> {
    let mut out = Vec::new();
    for row in rows {
        let known =
            MOBILE_SURFACES.contains(&row.surface.as_str()) || app_dirs.contains(&row.surface);
        if !known {
            out.push(finding(
                row,
                format!(
                    "surface `{}` is neither a directory under apps/ ({}) nor {}",
                    row.surface,
                    app_dirs.join(", "),
                    MOBILE_SURFACES.join(" or ")
                ),
            ));
        }
        if let Some(kind) = row.waived() {
            if !WAIVER_KINDS.contains(&kind) {
                out.push(finding(row, format!("unknown waiver kind `{kind}`")));
            }
            continue;
        }
        let mut prebuilt = false;
        for key in &row.keys {
            match resolve(library, key) {
                Some(c) => prebuilt |= compose::is_prebuilt(c),
                None => out.push(finding(
                    row,
                    format!("`{key}` resolves to no Library component"),
                )),
            }
        }
        if !prebuilt {
            out.push(finding(
                row,
                "carries no prebuilt screen or block key, and is not `waived: <kind>`".into(),
            ));
        }
    }
    out
}

/// Each app row's route exists among that app's pages.
pub fn check_routes(rows: &[Row], apps: &[AppPages]) -> Vec<Finding> {
    rows.iter()
        .filter_map(|row| {
            let app = apps.iter().find(|a| a.dir == row.surface)?;
            let exists = app.pages.iter().any(|p| p.route.path == row.route);
            (!exists).then(|| {
                finding(
                    row,
                    format!("apps/{} has no route `{}`", app.dir, row.route),
                )
            })
        })
        .collect()
}

/// Condition 3 of `compose --check`: every page that is neither waived nor
/// ratcheted has a row, a waived page's row names its waiver, and a row's
/// prebuilt keys are among the roots its page mounts.
pub fn check_agreement(
    rows: &[Row],
    library: &Library,
    apps: &[AppPages],
    listed: &BTreeMap<(String, String), usize>,
) -> Vec<Finding> {
    let mut out = Vec::new();
    for app in apps {
        for page in &app.pages {
            let key = (app.dir.clone(), page.route.path.clone());
            let row = rows
                .iter()
                .find(|r| r.surface == app.dir && r.route == page.route.path);
            let page_waiver = page.route.waiver.as_ref().map(|w| w.kind.as_str());
            let Some(row) = row else {
                if page_waiver.is_none() && !listed.contains_key(&key) {
                    out.push(Finding {
                        app: app.dir.clone(),
                        route: page.route.path.clone(),
                        page: page.route.component.clone(),
                        condition: format!("has no row in {SCREENS}"),
                        candidates: compose::candidates(library, page),
                    });
                }
                continue;
            };
            match (row.waived(), page_waiver) {
                (Some(row_kind), Some(kind)) if row_kind == kind => {}
                (Some(row_kind), _) => out.push(finding(
                    row,
                    format!(
                        "says `waived: {row_kind}` but the route carries {}",
                        page_waiver.map_or("no waiver".to_string(), |k| format!("`{k}`"))
                    ),
                )),
                (None, Some(kind)) => out.push(finding(
                    row,
                    format!("the route is waived as `{kind}`; the row must say `waived: {kind}`"),
                )),
                (None, None) if listed.contains_key(&key) => {}
                (None, None) => {
                    for c in row
                        .keys
                        .iter()
                        .filter_map(|k| resolve(library, k))
                        .filter(|c| compose::is_prebuilt(c))
                    {
                        if !page.mounted.contains(&c.key) {
                            out.push(finding(
                                row,
                                format!(
                                    "names `{}`, which {} does not mount (it mounts {})",
                                    c.key,
                                    page.route.component,
                                    if page.mounted.is_empty() {
                                        "none".to_string()
                                    } else {
                                        page.mounted.join(", ")
                                    }
                                ),
                            ));
                        }
                    }
                }
            }
        }
    }
    out
}
