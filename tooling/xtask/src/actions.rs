//! No GitHub Actions workflow runs here unless the owner approved it.
//!
//! Actions minutes are billed, and every check this repository has runs
//! locally through `cargo xtask ci` or `cargo xtask live`. A workflow file added
//! to `.github/workflows/` fails the gate until its name is in [`ALLOWED`],
//! which only the owner edits.

use std::path::Path;

pub const WORKFLOWS: &str = ".github/workflows";

/// Workflow file names the owner has approved to run on GitHub. Closed and
/// empty: a first entry is a spending decision, not a refactor.
pub const ALLOWED: &[&str] = &[];

type Fallible = Result<(), Box<dyn std::error::Error>>;

/// Workflow files under `root` whose names are not in [`ALLOWED`], sorted.
pub fn unapproved(root: &Path) -> std::io::Result<Vec<String>> {
    let dir = root.join(WORKFLOWS);
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        let workflow = name.ends_with(".yml") || name.ends_with(".yaml");
        if workflow && !ALLOWED.contains(&name.as_str()) {
            found.push(name);
        }
    }
    found.sort();
    Ok(found)
}

pub fn check(root: &Path) -> Fallible {
    let found = unapproved(root)?;
    if !found.is_empty() {
        return Err(format!(
            "unapproved GitHub Actions workflow(s) in {WORKFLOWS}: {}\n         \
             Actions minutes are billed; run the check from `cargo xtask ci` instead\n         \
             a workflow runs only once the owner adds it to ALLOWED in tooling/xtask/src/actions.rs",
            found.join(", ")
        )
        .into());
    }
    println!("no workflow runs on GitHub");
    Ok(())
}
