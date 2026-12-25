use std::path::PathBuf;
use std::process::Command;

use rv2_isa::screens::SCREENS;
use xtask::compose::{self, Plan};

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// A scratch git repository removed on drop.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str, origin: Option<&str>) -> Self {
        let root =
            std::env::temp_dir().join(format!("xtask-compose-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let s = Self(root);
        s.git(&["init", "-q"]);
        if let Some(url) = origin {
            s.git(&["remote", "add", "origin", url]);
        }
        s
    }

    fn git(&self, args: &[&str]) {
        let ok = Command::new("git")
            .arg("-C")
            .arg(&self.0)
            .args(args)
            .status()
            .unwrap()
            .success();
        assert!(ok, "git {args:?}");
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn foundation(commit: &str) -> String {
    format!(
        "[foundation]\nrepository = \"https://github.com/wolven-tech/rust-v2\"\ncommit = \"{commit}\"\ncontract_version = 3\n"
    )
}

#[test]
fn the_foundation_commit_must_be_forty_lowercase_hex_digits() {
    assert_eq!(
        compose::foundation_commit(&foundation(COMMIT)).unwrap(),
        COMMIT
    );
    for bad in [
        "main",
        "0123456",
        &COMMIT.to_uppercase(),
        &format!("{COMMIT}0"),
        "g123456789abcdef0123456789abcdef01234567",
    ] {
        assert!(
            compose::foundation_commit(&foundation(bad)).is_err(),
            "{bad}"
        );
    }
    assert!(compose::foundation_commit("[package]\ncommit = \"x\"\n").is_err());
}

#[test]
fn rust_v2_by_its_origin_runs_in_process_and_anything_else_is_a_fork() {
    let rust_v2 = Scratch::new("rust-v2", Some("git@github.com:wolven-tech/rust-v2.git"));
    assert_eq!(compose::plan(&rust_v2.0).unwrap(), Plan::InProcess);

    let fork = Scratch::new("fork", Some("git@github.com:wolven-tech/a-bet.git"));
    fork.write("foundation.toml", &foundation(COMMIT));
    assert_eq!(
        compose::plan(&fork.0).unwrap(),
        Plan::Installed {
            commit: COMMIT.into(),
            cached: false
        }
    );

    let bare = Scratch::new("no-origin", None);
    let missing = compose::plan(&bare.0).unwrap_err();
    assert!(missing.contains("foundation.toml"), "{missing}");
}

#[test]
fn the_installed_binary_is_reused_only_when_its_rev_matches() {
    let fork = Scratch::new("cache", Some("https://github.com/wolven-tech/a-bet"));
    fork.write("foundation.toml", &foundation(COMMIT));
    fork.write("target/rv2-isa/bin/rv2-isa", "");
    assert!(!compose::cached(&fork.0, COMMIT), "no .rev yet");
    fork.write(compose::REV_FILE, &format!("{COMMIT}\n"));
    assert!(compose::cached(&fork.0, COMMIT));
    assert_eq!(
        compose::plan(&fork.0).unwrap(),
        Plan::Installed {
            commit: COMMIT.into(),
            cached: true
        }
    );
    let other = "fedcba9876543210fedcba9876543210fedcba98";
    fork.write("foundation.toml", &foundation(other));
    assert_eq!(
        compose::plan(&fork.0).unwrap(),
        Plan::Installed {
            commit: other.into(),
            cached: false
        }
    );
}

#[test]
fn rust_v2_ships_an_empty_ratchet() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join(rv2_isa::ratchet::RATCHET)).unwrap();
    assert!(rv2_isa::ratchet::parse(&text).unwrap().is_empty());
}

#[test]
fn the_in_process_pass_reports_each_screens_finding_once() {
    let rust_v2 = Scratch::new("in-process", Some("git@github.com:wolven-tech/rust-v2.git"));
    rust_v2.write("Cargo.toml", "[workspace]\nmembers = [\"apps/*\"]\n");
    rust_v2.write(
        "apps/web/Cargo.toml",
        "[package]\nname = \"web\"\n\n[dependencies]\ndioxus = { workspace = true }\n",
    );
    rust_v2.write(
        "apps/web/src/main.rs",
        "use dioxus::prelude::*;\n#[component]\nfn Home() -> Element { rsx! { div {} } }\n\
         fn main() { dioxus::launch(Home); }\n",
    );
    rust_v2.write(SCREENS, "no table here\n");
    let library = rv2_isa::embedded().expect("the embedded index parses");
    let (_, findings) = compose::in_process_findings(&rust_v2.0, &library)
        .expect("a SCREENS.md without a table is a finding, not an abort");
    let no_table = findings
        .iter()
        .filter(|f| f.contains("has no table"))
        .count();
    assert_eq!(no_table, 1, "{findings:?}");
    let mut unique = findings.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), findings.len(), "{findings:?}");
}
