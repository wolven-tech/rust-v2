//! `.rv2/compose-ratchet.toml`: the routes that fail the composition gate
//! today, each with its raw-element count, compared against the copy at the
//! merge-base so a working-tree edit can lower a limit but never raise one
//! (006, "The ratchet").

use std::collections::BTreeMap;
use std::fmt::Write as _;

pub const RATCHET: &str = ".rv2/compose-ratchet.toml";

const HEADER: &str = "\
# Routes that fail `rv2-isa compose --check` today, with each page's
# raw-element count. Only removing an entry or lowering a count is allowed;
# the copy at the merge-base with the default branch is what is compared.
";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub app: String,
    pub route: String,
    pub raw: usize,
}

/// `[[page]]` tables of `app`, `route` and `raw`.
pub fn parse(text: &str) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    let mut current: Option<(Option<String>, Option<String>, Option<usize>)> = None;
    let finish = |c: Option<(Option<String>, Option<String>, Option<usize>)>,
                  out: &mut Vec<Entry>|
     -> Result<(), String> {
        if let Some((app, route, raw)) = c {
            match (app, route, raw) {
                (Some(app), Some(route), Some(raw)) => out.push(Entry { app, route, raw }),
                _ => return Err("a [[page]] needs app, route and raw".into()),
            }
        }
        Ok(())
    };
    for (n, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }
        if line == "[[page]]" {
            finish(current.take(), &mut out)?;
            current = Some((None, None, None));
            continue;
        }
        let bad = || format!("line {}: `{line}` is not part of a [[page]]", n + 1);
        let entry = current.as_mut().ok_or_else(bad)?;
        let (key, value) = line.split_once('=').ok_or_else(bad)?;
        let value = value.trim();
        let string = || {
            value
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .map(str::to_string)
                .ok_or_else(|| format!("line {}: `{value}` is not a string", n + 1))
        };
        match key.trim() {
            "app" => entry.0 = Some(string()?),
            "route" => entry.1 = Some(string()?),
            "raw" => {
                entry.2 = Some(
                    value
                        .parse()
                        .map_err(|_| format!("line {}: `{value}` is not a count", n + 1))?,
                );
            }
            other => return Err(format!("line {}: unknown key `{other}`", n + 1)),
        }
    }
    finish(current, &mut out)?;
    Ok(out)
}

pub fn render(entries: &[Entry]) -> String {
    let mut out = HEADER.to_string();
    for e in entries {
        let _ = write!(
            out,
            "\n[[page]]\napp = \"{}\"\nroute = \"{}\"\nraw = {}\n",
            e.app, e.route, e.raw
        );
    }
    out
}

/// The limits a check applies, and what the comparison found.
#[derive(Debug, Default)]
pub struct Limits {
    /// `(app, route)` → the most raw elements that page may hold.
    pub listed: BTreeMap<(String, String), usize>,
    pub findings: Vec<String>,
    /// `bootstrap ratchet` lines, printed for the adoption PR's review.
    pub notes: Vec<String>,
    /// Neither the base nor the working tree has the file.
    pub missing: bool,
}

/// Compare the working copy against the base copy. `bootstrap` is asked only
/// when the base lacks the file: a working-tree copy sets limits only where
/// it allows; anywhere else a hand-written file would be a reset.
pub fn limits(
    base: Option<&str>,
    work: Option<&str>,
    base_rev: &str,
    bootstrap: impl FnOnce() -> Result<(), String>,
) -> Limits {
    let mut out = Limits::default();
    let read = |text: &str, which: &str, out: &mut Limits| match parse(text) {
        Ok(entries) => Some(entries),
        Err(e) => {
            out.findings.push(format!("{RATCHET} ({which}): {e}"));
            None
        }
    };
    let key = |e: &Entry| (e.app.clone(), e.route.clone());
    match (base, work) {
        (None, None) => out.missing = true,
        (None, Some(work)) => {
            let Some(entries) = read(work, "working tree", &mut out) else {
                return out;
            };
            if let Err(why) = bootstrap() {
                for e in entries {
                    out.findings.push(format!(
                        "{RATCHET}: {} {} was added, but the base {base_rev} has no ratchet \
                         and this repository may not bootstrap one ({why}); compose the page instead",
                        e.app, e.route
                    ));
                }
                return out;
            }
            out.notes.push(format!(
                "bootstrap ratchet: {RATCHET} is not in the base yet; {} entr{}",
                entries.len(),
                if entries.len() == 1 { "y" } else { "ies" }
            ));
            for e in entries {
                out.notes
                    .push(format!("  {} {} raw {}", e.app, e.route, e.raw));
                out.listed.insert(key(&e), e.raw);
            }
        }
        (Some(base), work) => {
            let Some(base_entries) = read(base, base_rev, &mut out) else {
                return out;
            };
            let Some(work) = work else {
                out.findings.push(format!(
                    "{RATCHET} was deleted, but the base {base_rev} holds it; restore it"
                ));
                for e in base_entries {
                    out.listed.insert(key(&e), e.raw);
                }
                return out;
            };
            let work_entries = read(work, "working tree", &mut out).unwrap_or_default();
            let base_map: BTreeMap<_, _> = base_entries.iter().map(|e| (key(e), e.raw)).collect();
            for e in &work_entries {
                match base_map.get(&key(e)) {
                    None => out.findings.push(format!(
                        "{RATCHET}: {} {} was added; the ratchet only shrinks, so compose the page instead",
                        e.app, e.route
                    )),
                    Some(&limit) if e.raw > limit => {
                        out.findings.push(format!(
                            "{RATCHET}: {} {} raised from {limit} to {}; only lowering is allowed",
                            e.app, e.route, e.raw
                        ));
                        out.listed.insert(key(e), limit);
                    }
                    Some(&limit) => {
                        out.listed.insert(key(e), e.raw.min(limit));
                    }
                }
            }
        }
    }
    out
}
