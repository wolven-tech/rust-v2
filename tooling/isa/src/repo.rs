//! Which repository the gate is judging, and the git reads it needs (006,
//! "Terms": the foundation is read from rust-v2, not from the fork).

use std::path::Path;
use std::process::Command;

/// rust-v2 by its origin remote, normalised.
pub const RUST_V2: &str = "github.com/wolven-tech/rust-v2";

/// The `foundation.toml` `contract_version` that carries the composition
/// gate. A fork whose base copy is older may bootstrap a ratchet; the
/// adoption PR raises the version, and new bets are created at it, so they
/// can never bootstrap.
pub const GATE_CONTRACT: u32 = 3;

pub const FOUNDATION: &str = "foundation.toml";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Identity {
    /// Its origin is rust-v2: the Library is built from the working tree.
    RustV2,
    /// Anything else, including no origin at all.
    Fork,
}

/// `git@github.com:wolven-tech/rust-v2.git`, `https://github.com/…/rust-v2/`
/// and `ssh://git@github.com/…` all become `github.com/wolven-tech/rust-v2`.
pub fn normalise_origin(url: &str) -> String {
    let url = url.trim();
    let url = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .or_else(|| url.strip_prefix("ssh://"))
        .or_else(|| url.strip_prefix("git://"))
        .unwrap_or(url);
    let url = url.rsplit_once('@').map_or(url, |(_, host)| host);
    let url = url.trim_end_matches('/');
    let url = url.strip_suffix(".git").unwrap_or(url);
    url.replacen(':', "/", 1).to_ascii_lowercase()
}

/// A `foundation.toml` makes a fork whatever its origin: a bet cloned from
/// rust-v2 can keep rust-v2 as `origin` and push to a product remote, and it
/// must not get the gallery waiver or skip the pinned binary. The base copy
/// counts too, so deleting the file in a branch does not make it rust-v2.
pub fn identity(root: &Path) -> Identity {
    if root.join(FOUNDATION).is_file()
        || base(root).is_ok_and(|base| show(root, &base, FOUNDATION).is_some())
    {
        return Identity::Fork;
    }
    match git(root, &["remote", "get-url", "origin"]) {
        Some(url) if normalise_origin(&url) == RUST_V2 => Identity::RustV2,
        _ => Identity::Fork,
    }
}

/// The remote a ref such as `origin/main` or `refs/remotes/origin/HEAD`
/// belongs to, when its first segment names one.
pub fn remote_of(root: &Path, rev: &str) -> Option<String> {
    let rest = rev.strip_prefix("refs/remotes/").unwrap_or(rev);
    let (name, _) = rest.split_once('/')?;
    git(root, &["remote"])?
        .lines()
        .any(|r| r == name)
        .then(|| name.to_string())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foundation {
    pub commit: String,
    pub contract_version: Option<u32>,
}

/// The `[foundation]` table: `commit` must be 40 lowercase hex digits.
pub fn parse_foundation(text: &str) -> Result<Foundation, String> {
    let mut in_table = false;
    let mut commit = None;
    let mut contract_version = None;
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.starts_with('[') {
            in_table = line == "[foundation]";
            continue;
        }
        let Some((key, value)) = line.split_once('=').filter(|_| in_table) else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "commit" => commit = Some(value.trim_matches('"').to_string()),
            "contract_version" => {
                contract_version = Some(
                    value
                        .parse::<u32>()
                        .map_err(|_| format!("contract_version `{value}` is not a number"))?,
                );
            }
            _ => {}
        }
    }
    let commit = commit.ok_or("no [foundation] commit")?;
    if commit.len() != 40 || !commit.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')) {
        return Err(format!("commit `{commit}` is not a 40-character hex SHA"));
    }
    Ok(Foundation {
        commit,
        contract_version,
    })
}

/// `git -C root <args>` stdout, trimmed, when it succeeds.
pub fn git(root: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The default branch: `origin/HEAD`, else `origin/main`, else `main`.
pub fn default_ref(root: &Path) -> Result<String, String> {
    if let Some(head) = git(
        root,
        &["symbolic-ref", "--quiet", "refs/remotes/origin/HEAD"],
    ) {
        return Ok(head);
    }
    for candidate in ["refs/remotes/origin/main", "refs/heads/main"] {
        if git(root, &["rev-parse", "--verify", "--quiet", candidate]).is_some() {
            return Ok(candidate.to_string());
        }
    }
    Err("no default branch: looked for refs/remotes/origin/HEAD, origin/main and main".into())
}

/// `git merge-base HEAD <default>`.
pub fn base(root: &Path) -> Result<String, String> {
    let default = default_ref(root)?;
    git(root, &["merge-base", "HEAD", &default])
        .ok_or_else(|| format!("HEAD has no merge-base with {default}"))
}

/// `git show <rev>:<path>`, or `None` when the commit has no such file.
pub fn show(root: &Path, rev: &str, path: &str) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["show", &format!("{rev}:{path}")])
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Some commit on any ref has touched `path`.
pub fn ever_existed(root: &Path, path: &str) -> bool {
    git(root, &["log", "--all", "--format=%H", "--", path]).is_some_and(|out| !out.is_empty())
}

/// Some commit reachable from `rev` has touched `path`.
pub fn existed_at(root: &Path, rev: &str, path: &str) -> bool {
    git(root, &["log", "--format=%H", rev, "--", path]).is_some_and(|out| !out.is_empty())
}
