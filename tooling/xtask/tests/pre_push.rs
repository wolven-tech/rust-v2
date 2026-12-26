//! `.husky/pre-push` finds a `timeout`: stock macOS has none, Homebrew's
//! coreutils installs `gtimeout`.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A directory of fake binaries, each printing its name and arguments.
struct Bin(PathBuf);

impl Bin {
    fn new(name: &str, fakes: &[&str]) -> Self {
        let dir =
            std::env::temp_dir().join(format!("xtask-pre-push-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for fake in fakes {
            let path = dir.join(fake);
            std::fs::write(&path, format!("#!/bin/sh\necho {fake} \"$@\"\n")).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        Self(dir)
    }

    fn run_hook(&self) -> Output {
        let hook = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.husky/pre-push");
        Command::new("/bin/sh")
            .arg(hook)
            .env_clear()
            .env("PATH", &self.0)
            .output()
            .unwrap()
    }
}

impl Drop for Bin {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_hook_prefers_timeout_and_keeps_its_kill_grace_and_ceiling() {
    let bin = Bin::new("both", &["timeout", "gtimeout"]);
    let out = bin.run_hook();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "timeout -k 15 300 cargo xtask compose"
    );
}

#[test]
fn the_hook_falls_back_to_gtimeout() {
    let bin = Bin::new("gnu", &["gtimeout"]);
    let out = bin.run_hook();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "gtimeout -k 15 300 cargo xtask compose"
    );
}

#[test]
fn the_hook_fails_naming_both_when_neither_exists() {
    let bin = Bin::new("none", &[]);
    let out = bin.run_hook();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("timeout") && stderr.contains("gtimeout"),
        "{stderr}"
    );
}
