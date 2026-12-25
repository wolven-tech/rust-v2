//! `rv2-isa compose --report <repo> --rev <ref>`: the composition audit of
//! another repository, read from one commit (006, "Retrofit").
//!
//! It reads the tree at `<ref>` through `git ls-tree` and `git show`, never
//! the working tree, so a stale or dirty checkout cannot skew it, and it has
//! no write path: a test asserts this file names no file-writing API.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::compose::{self, AppPages};
use crate::index::Fallible;
use crate::library::Library;
use crate::repo;
use crate::tree::Tree;

/// One commit of a repository, as a [`Tree`].
pub struct GitTree {
    repo: PathBuf,
    rev: String,
    files: BTreeSet<String>,
}

impl GitTree {
    pub fn new(repo: &Path, rev: &str) -> Fallible<Self> {
        let listing = repo::git(repo, &["ls-tree", "-r", "--name-only", "--full-tree", rev])
            .ok_or_else(|| format!("{}: cannot list {rev}", repo.display()))?;
        Ok(Self {
            repo: repo.to_path_buf(),
            rev: rev.to_string(),
            files: listing.lines().map(str::to_string).collect(),
        })
    }
}

fn key(path: &Path) -> String {
    path.to_string_lossy().trim_start_matches("./").to_string()
}

impl Tree for GitTree {
    fn read(&self, path: &Path) -> Option<String> {
        let path = key(path);
        if !self.files.contains(&path) {
            return None;
        }
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.repo)
            .args(["show", &format!("{}:{path}", self.rev)])
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn dirs(&self, dir: &Path) -> Vec<String> {
        let prefix = format!("{}/", key(dir).trim_end_matches('/'));
        let names: BTreeSet<String> = self
            .files
            .iter()
            .filter_map(|f| f.strip_prefix(&prefix))
            .filter_map(|rest| rest.split_once('/').map(|(d, _)| d.to_string()))
            .collect();
        names.into_iter().collect()
    }

    fn is_file(&self, path: &Path) -> bool {
        self.files.contains(&key(path))
    }
}

/// What a bet needs from rust-v2 for the gate, each with the path that
/// shows it is present.
pub const FOUNDATION_PIECES: &[(&str, &str)] = &[
    ("rv2-kit", "crates/rv2-kit/Cargo.toml"),
    ("rv2-affect", "crates/rv2-affect/Cargo.toml"),
    ("rv2-shadcn", "crates/rv2-shadcn/Cargo.toml"),
    ("tooling/isa", "tooling/isa/Cargo.toml"),
    ("compose checks", "tooling/xtask/src/compose.rs"),
    (".husky/pre-push", ".husky/pre-push"),
];

/// The audit of one repository at one commit.
#[derive(Debug)]
pub struct Report {
    pub repo: PathBuf,
    pub rev: String,
    pub sha: String,
    pub apps: Vec<AppPages>,
    /// Foundation pieces absent at that commit.
    pub missing: Vec<&'static str>,
}

/// Audit `repo` at `rev`, or at its default branch.
pub fn audit(repo_path: &Path, rev: Option<&str>, library: &Library) -> Fallible<Report> {
    let repo_path = repo_path
        .canonicalize()
        .map_err(|e| format!("{}: {e}", repo_path.display()))?;
    if repo::git(&repo_path, &["rev-parse", "--git-dir"]).is_none() {
        return Err(format!("{}: not a git repository", repo_path.display()).into());
    }
    let rev = match rev {
        Some(rev) => rev.to_string(),
        None => {
            repo::default_ref(&repo_path).map_err(|e| format!("{}: {e}", repo_path.display()))?
        }
    };
    if let Some(remote) = repo::remote_of(&repo_path, &rev)
        && repo::identity(&repo_path) == repo::Identity::Fork
        && repo::git(&repo_path, &["remote", "get-url", &remote])
            .is_some_and(|url| repo::normalise_origin(&url) == repo::RUST_V2)
    {
        let others: Vec<String> = repo::git(&repo_path, &["remote"])
            .unwrap_or_default()
            .lines()
            .filter(|r| *r != remote)
            .map(|r| format!("{r}/<branch>"))
            .collect();
        return Err(format!(
            "{}: `{rev}` is on remote `{remote}`, which is rust-v2 itself, not this fork; \
             audit the fork's own remote instead: {}",
            repo_path.display(),
            if others.is_empty() {
                "none configured".to_string()
            } else {
                others.join(", ")
            }
        )
        .into());
    }
    let sha = repo::git(
        &repo_path,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{rev}^{{commit}}"),
        ],
    )
    .ok_or_else(|| format!("{}: no commit `{rev}`", repo_path.display()))?;
    let tree = GitTree::new(&repo_path, &sha)?;
    let apps =
        compose::analyse(&tree, library).map_err(|e| format!("{}: {e}", repo_path.display()))?;
    if apps.is_empty() {
        return Err(format!(
            "{}: no product sources (no dioxus app under apps/)",
            repo_path.display()
        )
        .into());
    }
    let missing = FOUNDATION_PIECES
        .iter()
        .filter(|(_, path)| !tree.is_file(Path::new(path)))
        .map(|(name, _)| *name)
        .collect();
    Ok(Report {
        repo: repo_path,
        rev,
        sha,
        apps,
        missing,
    })
}

impl Report {
    /// One line per page, each with the ref and its SHA.
    pub fn lines(&self, library: &Library) -> Vec<String> {
        let at = format!("{}@{}", self.rev, self.sha);
        let mut out = vec![format!(
            "{} {at} missing: {}",
            self.repo.display(),
            if self.missing.is_empty() {
                "none".to_string()
            } else {
                self.missing.join(", ")
            }
        )];
        for app in &self.apps {
            if app.no_router {
                out.push(format!("{at} apps/{} no router", app.dir));
            }
            for page in &app.pages {
                let closure: Vec<&str> = page.closure.iter().map(|(_, _, n)| n.as_str()).collect();
                out.push(format!(
                    "{at} apps/{} {} ({}) prebuilt {} raw {} closure [{}] candidates [{}]",
                    app.dir,
                    page.route.path,
                    page.route.component,
                    page.mounted.len(),
                    page.raw.len(),
                    closure.join(", "),
                    compose::candidates(library, page).join(", ")
                ));
            }
        }
        out
    }
}
