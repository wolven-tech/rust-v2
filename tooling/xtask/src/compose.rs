//! `cargo xtask compose`: `rv2-isa compose --check` and `screens --check`
//! (ADR 006, "Composition is enforced, not suggested", "Where it runs").
//!
//! In rust-v2 both run in process against the working tree. In a fork the
//! gate's inputs must not be editable by the code it judges, so xtask
//! installs `rv2-isa` from rust-v2 at the `foundation.toml` commit and runs
//! that binary with `--embedded`: the Library and the foundation crate list
//! then come from rust-v2, never from the fork's vendored copies.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use rv2_isa::compose;
use rv2_isa::index::Mode;
use rv2_isa::library::Library;
use rv2_isa::repo::{self, FOUNDATION, Identity};
use rv2_isa::screens::{self, SCREENS};
use rv2_isa::tree::Fs;

use crate::{Fallible, process};

/// Where a fork installs rv2-isa from. A constant, so a fork's own files
/// cannot point the install anywhere else.
pub const RUST_V2_GIT: &str = "https://github.com/wolven-tech/rust-v2";
/// The `cargo install --root`, under the fork's rebuildable `target/`.
pub const INSTALL_ROOT: &str = "target/rv2-isa";
/// The revision the cached binary was installed from.
pub const REV_FILE: &str = "target/rv2-isa/.rev";
const INSTALL_DEADLINE: Duration = Duration::from_secs(300);

/// The `foundation.toml` commit: 40 lowercase hex digits, nothing else.
pub fn foundation_commit(text: &str) -> Result<String, String> {
    repo::parse_foundation(text)
        .map(|f| f.commit)
        .map_err(|e| format!("{FOUNDATION}: {e}"))
}

pub fn installed_binary(root: &Path) -> PathBuf {
    root.join(INSTALL_ROOT).join("bin").join("rv2-isa")
}

/// The cached binary was installed from `commit`.
pub fn cached(root: &Path, commit: &str) -> bool {
    installed_binary(root).is_file()
        && std::fs::read_to_string(root.join(REV_FILE)).is_ok_and(|rev| rev.trim() == commit)
}

/// How the checks will run for the workspace at `root`.
#[derive(Debug, PartialEq, Eq)]
pub enum Plan {
    /// rust-v2 by its origin: in process, against the working tree.
    InProcess,
    /// A fork: the rv2-isa installed from rust-v2 at `commit`.
    Installed { commit: String, cached: bool },
}

pub fn plan(root: &Path) -> Result<Plan, String> {
    if repo::identity(root) == Identity::RustV2 {
        return Ok(Plan::InProcess);
    }
    let text = std::fs::read_to_string(root.join(FOUNDATION))
        .map_err(|e| format!("{FOUNDATION}: {e}; a fork must carry it"))?;
    let commit = foundation_commit(&text)?;
    let cached = cached(root, &commit);
    Ok(Plan::Installed { commit, cached })
}

/// Both checks over the workspace at `root`.
pub fn run(root: &Path) -> Fallible {
    match plan(root)? {
        Plan::InProcess => in_process(root),
        Plan::Installed { commit, cached } => {
            if !cached {
                install(root, &commit)?;
            }
            fork(root)
        }
    }
}

fn in_process(root: &Path) -> Fallible {
    let library = Library::build(root, Mode::Strict)?;
    let (outcome, findings) = in_process_findings(root, &library)?;
    for note in &outcome.notes {
        println!("{note}");
    }
    if findings.is_empty() {
        println!("compose: {} routed pages pass", outcome.pages);
        return Ok(());
    }
    for finding in &findings {
        println!("{finding}");
    }
    Err(format!(
        "{} composition finding(s) over {} routed pages",
        findings.len(),
        outcome.pages
    )
    .into())
}

/// `compose --check` plus the `screens --check` rows and routes, each
/// finding once. `compose::check` already reports a missing or unparsable
/// SCREENS.md, so that is not raised again here.
pub fn in_process_findings(
    root: &Path,
    library: &Library,
) -> Fallible<(compose::Outcome, Vec<String>)> {
    let outcome = compose::check(root, library, Identity::RustV2)?;
    let mut findings: Vec<String> = outcome.findings.iter().map(ToString::to_string).collect();
    if let Some(rows) = std::fs::read_to_string(root.join(SCREENS))
        .ok()
        .and_then(|text| screens::rows(&text).ok())
    {
        let apps = compose::analyse(&Fs::new(root), library)?;
        let dirs: Vec<String> = apps.iter().map(|a| a.dir.clone()).collect();
        let mut more = screens::check_rows(&rows, library, &dirs);
        more.extend(screens::check_routes(&rows, &apps));
        findings.extend(more.iter().map(ToString::to_string));
    }
    let mut seen = std::collections::HashSet::new();
    findings.retain(|f| seen.insert(f.clone()));
    Ok((outcome, findings))
}

fn fork(root: &Path) -> Fallible {
    let binary = installed_binary(root);
    let root_arg = root.to_string_lossy().into_owned();
    for check in [["compose", "--check"], ["screens", "--check"]] {
        process::run_with_deadline(
            Command::new(&binary)
                .args(check)
                .args(["--embedded", "--root", &root_arg]),
            process::step_deadline(),
        )?;
    }
    Ok(())
}

/// `cargo install` rv2-isa at `commit`, under the build lock when this
/// machine has one, and record the revision.
fn install(root: &Path, commit: &str) -> Fallible {
    let install_root = root.join(INSTALL_ROOT);
    let install = [
        "install",
        "--locked",
        "--git",
        RUST_V2_GIT,
        "--rev",
        commit,
        "rv2-isa",
        "--root",
    ];
    let mut command = if Command::new("cos").arg("--version").output().is_ok() {
        let mut c = Command::new("cos");
        c.args(["lock", "run", "--", "cargo"]);
        c
    } else {
        Command::new("cargo")
    };
    command.args(install).arg(&install_root);
    process::run_with_deadline(&mut command, INSTALL_DEADLINE.min(process::step_deadline()))?;
    std::fs::write(root.join(REV_FILE), format!("{commit}\n"))?;
    Ok(())
}
