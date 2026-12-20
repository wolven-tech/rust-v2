//! `main`'s branch protection, kept as data in `.github/branch-protection.json`.
//!
//! No status check is required: no workflow runs on GitHub (`actions.rs`), so a
//! required context would block every pull request on a check that never
//! arrives. The settings live in the repository so a change to them goes
//! through review, and this command reports where GitHub has drifted from the
//! file.
//!
//! - `cargo xtask protection` — compare GitHub's settings with the file.
//! - `cargo xtask protection --apply` — write the file to GitHub, then compare.
//!   Needs admin on the repository.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use serde_json::Value;

use crate::{Fallible, process};

pub const POLICY: &str = ".github/branch-protection.json";
const BRANCH: &str = "main";
const GH_DEADLINE: Duration = Duration::from_secs(30);

pub fn run(root: &Path, apply: bool) -> Fallible {
    let policy: Value = serde_json::from_str(&std::fs::read_to_string(root.join(POLICY))?)?;

    let required = required_contexts(&policy);
    if !required.is_empty() {
        return Err(format!("{POLICY} requires {required:?}, which no workflow reports").into());
    }

    let repo = gh(&[
        "repo",
        "view",
        "--json",
        "nameWithOwner",
        "--jq",
        ".nameWithOwner",
    ])?
    .trim()
    .to_string();
    let endpoint = format!("repos/{repo}/branches/{BRANCH}/protection");

    if apply {
        let input = root.join(POLICY);
        gh(&[
            "api",
            "-X",
            "PUT",
            &endpoint,
            "--input",
            &input.to_string_lossy(),
        ])?;
        println!("applied {POLICY} to {repo}:{BRANCH}");
    }

    let live = match gh(&["api", &endpoint]) {
        Ok(body) => Some(serde_json::from_str::<Value>(&body)?),
        Err(error) if error.to_string().contains("Branch not protected") => None,
        Err(error) => return Err(error),
    };

    let problems = drift(&policy, live.as_ref());
    if !problems.is_empty() {
        eprintln!("{}", problems.join("\n"));
        return Err(format!(
            "{repo}:{BRANCH} does not match {POLICY}\n         \
             an admin runs `cargo xtask protection --apply`"
        )
        .into());
    }
    println!("{repo}:{BRANCH} matches {POLICY}");
    Ok(())
}

pub fn required_contexts(settings: &Value) -> BTreeSet<String> {
    settings["required_status_checks"]["contexts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|context| context.as_str().map(str::to_string))
        .collect()
}

/// Where GitHub's settings (`None` when the branch is unprotected) differ from
/// the policy. GitHub answers booleans as `{"enabled": bool}`; the policy file
/// is in the request shape, where they are bare.
pub fn drift(policy: &Value, live: Option<&Value>) -> Vec<String> {
    let Some(live) = live else {
        return vec![format!("{BRANCH} is not protected")];
    };

    let mut problems = Vec::new();

    let want = required_contexts(policy);
    let have = required_contexts(live);
    if want != have {
        problems.push(format!("required checks: want {want:?}, have {have:?}"));
    }

    let strict = |settings: &Value| settings["required_status_checks"]["strict"].as_bool();
    if strict(policy) != strict(live) {
        problems.push(format!(
            "strict: want {:?}, have {:?}",
            strict(policy),
            strict(live)
        ));
    }

    for key in ["enforce_admins", "allow_force_pushes", "allow_deletions"] {
        let want = policy[key].as_bool();
        let have = live[key]["enabled"].as_bool();
        if want != have {
            problems.push(format!("{key}: want {want:?}, have {have:?}"));
        }
    }

    problems
}

/// `gh` with a deadline. A wedged network call is killed and reaped rather than
/// waited on.
fn gh(args: &[&str]) -> Fallible<String> {
    let output = process::output_with_deadline(Command::new("gh").args(args), GH_DEADLINE)
        .map_err(|e| format!("{e}; install the GitHub CLI and `gh auth login`"))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        return Err(format!(
            "`gh {}` failed: {} {}",
            args.join(" "),
            stdout.trim(),
            stderr.trim()
        )
        .into());
    }
    Ok(stdout.into_owned())
}
