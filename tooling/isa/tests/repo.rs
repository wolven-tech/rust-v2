use std::path::PathBuf;
use std::process::Command;

use rv2_isa::repo::{self, Identity};

const RUST_V2_URL: &str = "git@github.com:wolven-tech/rust-v2.git";
const FOUNDATION: &str = "[foundation]\nrepository = \"https://github.com/wolven-tech/rust-v2\"\n\
     commit = \"0123456789abcdef0123456789abcdef01234567\"\ncontract_version = 3\n";

/// A scratch git repository removed on drop.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("rv2-repo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let s = Self(root);
        s.git(&["init", "-q", "-b", "main"]);
        s
    }

    fn write(&self, path: &str, text: &str) -> &Self {
        let path = self.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
        self
    }

    fn git(&self, args: &[&str]) {
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.0)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    /// Commit everything and point `refs/remotes/<remote>/main` at it.
    fn commit_as(&self, remote: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", "c"]);
        self.git(&["update-ref", &format!("refs/remotes/{remote}/main"), "HEAD"]);
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_repository_with_a_foundation_file_is_a_fork_even_when_its_origin_is_rust_v2() {
    let s = Scratch::new("identity-foundation");
    s.git(&["remote", "add", "origin", RUST_V2_URL]);
    assert_eq!(repo::identity(&s.0), Identity::RustV2);
    s.write("foundation.toml", FOUNDATION);
    assert_eq!(repo::identity(&s.0), Identity::Fork);
}

#[test]
fn deleting_foundation_toml_in_a_branch_leaves_the_repository_a_fork() {
    let s = Scratch::new("identity-deleted");
    s.git(&["remote", "add", "origin", RUST_V2_URL]);
    s.write("foundation.toml", FOUNDATION).commit_as("origin");
    s.git(&["checkout", "-q", "-b", "drop-foundation"]);
    std::fs::remove_file(s.0.join("foundation.toml")).unwrap();
    assert_eq!(repo::identity(&s.0), Identity::Fork, "uncommitted deletion");
    s.git(&["commit", "-q", "-am", "drop"]);
    assert_eq!(repo::identity(&s.0), Identity::Fork, "committed deletion");
}

#[test]
fn a_report_refuses_a_rev_on_rust_v2_in_a_fork_and_names_the_other_remotes() {
    let s = Scratch::new("report-wrong-remote");
    s.git(&["remote", "add", "origin", RUST_V2_URL]);
    s.git(&[
        "remote",
        "add",
        "ready-play-days",
        "git@github.com:wolven-tech/ready-play-days.git",
    ]);
    s.write("foundation.toml", FOUNDATION).commit_as("origin");
    let library = rv2_isa::embedded().expect("the embedded index parses");
    let refused = match rv2_isa::report::audit(&s.0, Some("origin/main"), &library) {
        Ok(_) => panic!("a fork's report at rust-v2's own main is refused"),
        Err(e) => e.to_string(),
    };
    assert!(refused.contains("rust-v2"), "{refused}");
    assert!(refused.contains("ready-play-days"), "{refused}");
}
