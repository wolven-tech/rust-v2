//! What a bare `cargo xtask ci` remembers between runs, and what it prints
//! before and after each phase.
//!
//! Each phase fits the 5-minute ceiling on its own; four in sequence do not.
//! Run as `timeout 300 cargo xtask ci`, the whole gate died at exit 124 with no
//! verdict, and the rerun started again from rustfmt: 26 such kills in a month
//! (2026-11-26..12-26), 9,849 s, none of them ever able to pass. A phase that
//! passed is now stamped with the exact tree it passed on, and a bare `ci`
//! skips it while the tree is unchanged, so repeated runs under one cap make
//! progress instead of repeating the first phase. `cargo xtask ci <phase>`
//! always runs the phase.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::{Fallible, capture};

/// A stamp older than this is ignored. A new RustSec advisory or a yanked
/// release arrives without any change to the tree, and `lint`'s supply-chain
/// step exists to catch exactly that.
pub const STAMP_MAX_AGE: Duration = Duration::from_secs(6 * 60 * 60);

/// Below this much free space on the build directory's volume a phase is
/// refused before cargo starts. A worktree's `target/` grows by several GiB
/// on a cold build, and ENOSPC surfaces as a corrupt dep-graph several minutes
/// into the compile rather than as a clear error.
pub const MIN_FREE_BYTES: u64 = 10 * 1024 * 1024 * 1024;

/// The build directory: `CARGO_TARGET_DIR` when set, `target/` otherwise.
pub fn target_dir(root: &Path) -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), PathBuf::from)
}

fn stamp_dir(target: &Path) -> PathBuf {
    target.join("xtask-ci")
}

/// Identifies everything a phase's verdict depends on: the git tree of the
/// working copy (tracked changes and untracked, non-ignored files included),
/// the toolchain and `RUSTFLAGS`.
///
/// The tree is written through a scratch copy of the real index, so the
/// developer's staging area is never touched, and the copy keeps the index's
/// stat cache, so only files that changed are hashed.
pub fn tree_key(root: &Path, target: &Path) -> Fallible<String> {
    let git = |args: &[&str]| capture(Command::new("git").current_dir(root).args(args));
    let index =
        PathBuf::from(git(&["rev-parse", "--path-format=absolute", "--git-path", "index"])?.trim());
    let scratch = stamp_dir(target);
    std::fs::create_dir_all(&scratch)?;
    let scratch_index = scratch.join("index");
    if index.exists() {
        std::fs::copy(&index, &scratch_index)?;
    } else {
        let _ = std::fs::remove_file(&scratch_index);
    }
    let with_index = |args: &[&str]| {
        capture(
            Command::new("git")
                .current_dir(root)
                .env("GIT_INDEX_FILE", &scratch_index)
                .args(args),
        )
    };
    with_index(&["add", "--all", "--", "."])?;
    let tree = with_index(&["write-tree"])?;
    let toolchain = capture(Command::new("rustc").current_dir(root).arg("-vV"))?;
    let rustflags = std::env::var("RUSTFLAGS").unwrap_or_default();
    Ok(format!(
        "{}\n{}\nRUSTFLAGS={rustflags}",
        tree.trim(),
        toolchain.trim()
    ))
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// Whether `phase` passed on exactly `key` within [`STAMP_MAX_AGE`].
pub fn is_green(target: &Path, phase: &str, key: &str) -> bool {
    let Ok(stamp) = std::fs::read_to_string(stamp_dir(target).join(phase)) else {
        return false;
    };
    let Some((at, stamped_key)) = stamp.split_once('\n') else {
        return false;
    };
    let fresh = at
        .parse::<u64>()
        .is_ok_and(|at| now_secs().saturating_sub(at) < STAMP_MAX_AGE.as_secs());
    fresh && stamped_key == key
}

/// Record that `phase` passed on `key`.
pub fn mark_green(target: &Path, phase: &str, key: &str) -> Fallible {
    let dir = stamp_dir(target);
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join(phase), format!("{}\n{key}", now_secs()))?;
    Ok(())
}

/// Free bytes on the volume holding `path` (or its nearest existing parent),
/// from POSIX `df -Pk`.
pub fn free_bytes(path: &Path) -> Fallible<u64> {
    let existing = path
        .ancestors()
        .find(|candidate| candidate.exists())
        .ok_or("no existing parent directory")?;
    let out = capture(Command::new("df").arg("-Pk").arg(existing))?;
    let kib = out
        .lines()
        .nth(1)
        .and_then(|line| line.split_whitespace().nth(3))
        .and_then(|avail| avail.parse::<u64>().ok())
        .ok_or_else(|| format!("unexpected `df -Pk` output: {out}"))?;
    Ok(kib * 1024)
}

/// One line with the machine's state, so a slow phase can be read against
/// the load it ran under without a separate probe.
pub fn machine_line(target: &Path) -> String {
    let load = capture(&mut Command::new("uptime"))
        .ok()
        .and_then(|out| {
            out.rsplit_once("load average")
                .map(|(_, rest)| rest.trim_start_matches(['s', ':', ' ']).trim().to_string())
        })
        .unwrap_or_else(|| "unknown".into());
    let cores = std::thread::available_parallelism().map_or(0, std::num::NonZero::get);
    let free = free_bytes(target).map_or_else(
        |_| "unknown".into(),
        |bytes| format!("{:.1} GiB", gib(bytes)),
    );
    format!("load {load} on {cores} cores, {free} free for the build directory")
}

/// Refuse to start a compile with less than [`MIN_FREE_BYTES`] free.
pub fn check_disk(target: &Path) -> Fallible {
    let free = free_bytes(target)?;
    if free < MIN_FREE_BYTES {
        return Err(format!(
            "{:.1} GiB free for {}, under the {:.0} GiB the gate needs\n         \
             free space first: `target-gc propose` lists idle build directories",
            gib(free),
            target.display(),
            gib(MIN_FREE_BYTES)
        )
        .into());
    }
    Ok(())
}

#[expect(clippy::cast_precision_loss, reason = "a display value")]
fn gib(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0 * 1024.0)
}
