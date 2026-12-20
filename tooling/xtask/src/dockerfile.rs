//! The API image sees every crate the workspace needs.
//!
//! The Dockerfile once copied a hand-kept list of member manifests. Seven
//! members and the `[patch.crates-io]` source were added after it was written,
//! so `cargo fetch --locked` could no longer resolve the workspace and the image
//! did not build, with nothing to notice. It now copies the whole context, and
//! `.dockerignore` is an allowlist; the drift that remains possible is a member
//! or patch path the allowlist leaves out, which this check reports.

use std::path::Path;

pub const DOCKERFILE: &str = "Dockerfile";
pub const DOCKERIGNORE: &str = ".dockerignore";

/// Files outside any member that the build reads.
const ROOT_INPUTS: &[&str] = &["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo"];

use crate::Fallible;

pub fn check(root: &Path) -> Fallible {
    let manifest = std::fs::read_to_string(root.join("Cargo.toml"))?;
    let ignore = std::fs::read_to_string(root.join(DOCKERIGNORE))?;
    let dockerfile = std::fs::read_to_string(root.join(DOCKERFILE))?;

    let mut problems: Vec<String> = build_inputs(&manifest)?
        .into_iter()
        .filter(|path| !reaches_context(&ignore, path))
        .map(|path| format!("{path} is excluded by {DOCKERIGNORE}"))
        .collect();
    if !copies_context_before_build(&dockerfile) {
        problems.push(format!(
            "{DOCKERFILE} does not `COPY . .` before its `cargo build`"
        ));
    }
    if !problems.is_empty() {
        return Err(problems.join("\n         ").into());
    }
    println!("every member and patch source reaches the image");
    Ok(())
}

/// Workspace members, path patches and the root files the build reads.
pub fn build_inputs(manifest: &str) -> Result<Vec<String>, toml::de::Error> {
    let manifest: toml::Value = toml::from_str(manifest)?;
    let mut inputs: Vec<String> = ROOT_INPUTS.iter().map(|s| s.to_string()).collect();
    let members = manifest
        .get("workspace")
        .and_then(|w| w.get("members"))
        .and_then(toml::Value::as_array);
    inputs.extend(
        members
            .into_iter()
            .flatten()
            .filter_map(|m| m.as_str().map(str::to_string)),
    );
    let patches = manifest.get("patch").and_then(toml::Value::as_table);
    for registry in patches.into_iter().flat_map(|table| table.values()) {
        let crates = registry
            .as_table()
            .into_iter()
            .flat_map(|table| table.values());
        inputs.extend(crates.filter_map(|dep| dep.get("path")?.as_str().map(str::to_string)));
    }
    Ok(inputs)
}

/// Whether `.dockerignore` leaves `path` in the build context. Last matching
/// pattern wins and `!` re-includes, as Docker does. Supported patterns: `*`,
/// a path or path prefix, and `**/` followed by a path; anything else is
/// treated as not matching, which can only make this check stricter for an
/// allowlist that starts with `*`.
pub fn reaches_context(dockerignore: &str, path: &str) -> bool {
    let path: Vec<&str> = path.trim_matches('/').split('/').collect();
    let mut included = true;
    for line in dockerignore.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (negated, pattern) = match line.strip_prefix('!') {
            Some(rest) => (true, rest),
            None => (false, line),
        };
        if pattern_matches(pattern, &path) {
            included = negated;
        }
    }
    included
}

fn pattern_matches(pattern: &str, path: &[&str]) -> bool {
    let pattern = pattern.trim_start_matches('/').trim_end_matches('/');
    if pattern == "*" {
        return true;
    }
    if let Some(rest) = pattern.strip_prefix("**/") {
        let rest: Vec<&str> = rest.split('/').collect();
        return (0..path.len()).any(|start| path[start..].starts_with(&rest));
    }
    if pattern.contains(['*', '?', '[']) {
        return false;
    }
    let pattern: Vec<&str> = pattern.split('/').collect();
    path.starts_with(&pattern)
}

/// `COPY . .` appears before the first `cargo build`, which may sit on a `RUN`
/// instruction's continuation line (after its `--mount` flags).
pub fn copies_context_before_build(dockerfile: &str) -> bool {
    let mut copied = false;
    for line in dockerfile.lines().map(str::trim) {
        if line.split_whitespace().collect::<Vec<_>>() == ["COPY", ".", "."] {
            copied = true;
        }
        if !line.starts_with('#') && line.contains("cargo build") {
            return copied;
        }
    }
    false
}
