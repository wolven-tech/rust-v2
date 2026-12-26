use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::ci_state;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xtask-ci-state-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn git(root: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(root)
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
    String::from_utf8(out.stdout).unwrap()
}

fn repo(name: &str) -> PathBuf {
    let root = scratch(name);
    git(&root, &["init", "-q"]);
    std::fs::write(root.join(".gitignore"), "target/\n").unwrap();
    std::fs::write(root.join("a.rs"), "fn a() {}\n").unwrap();
    git(&root, &["add", "."]);
    git(&root, &["commit", "-qm", "init"]);
    root
}

#[test]
fn the_tree_key_changes_with_a_tracked_edit_and_an_untracked_file_but_not_an_ignored_one() {
    let root = repo("key");
    let clean = ci_state::tree_key(&root, &root.join("target")).unwrap();
    assert_eq!(
        clean,
        ci_state::tree_key(&root, &root.join("target")).unwrap(),
        "the key is stable"
    );

    std::fs::create_dir_all(root.join("target")).unwrap();
    std::fs::write(root.join("target/out"), "build output").unwrap();
    assert_eq!(
        clean,
        ci_state::tree_key(&root, &root.join("target")).unwrap(),
        "ignored files do not count"
    );

    std::fs::write(root.join("new.rs"), "fn b() {}\n").unwrap();
    let untracked = ci_state::tree_key(&root, &root.join("target")).unwrap();
    assert_ne!(clean, untracked, "an untracked file counts");

    std::fs::write(root.join("a.rs"), "fn a() { 1; }\n").unwrap();
    assert_ne!(
        untracked,
        ci_state::tree_key(&root, &root.join("target")).unwrap(),
        "a tracked edit counts"
    );
}

#[test]
fn computing_the_tree_key_leaves_the_staging_area_alone() {
    let root = repo("staging");
    std::fs::write(root.join("new.rs"), "fn b() {}\n").unwrap();
    let before = git(&root, &["status", "--porcelain"]);
    ci_state::tree_key(&root, &root.join("target")).unwrap();
    assert_eq!(before, git(&root, &["status", "--porcelain"]));
    assert_eq!(before.trim(), "?? new.rs");
}

#[test]
fn a_phase_is_green_only_on_the_tree_it_passed_on() {
    let root = repo("stamp");
    let key = ci_state::tree_key(&root, &root.join("target")).unwrap();
    assert!(
        !ci_state::is_green(&root.join("target"), "lint", &key),
        "no stamp yet"
    );

    ci_state::mark_green(&root.join("target"), "lint", &key).unwrap();
    assert!(ci_state::is_green(&root.join("target"), "lint", &key));
    assert!(
        !ci_state::is_green(&root.join("target"), "build", &key),
        "stamps are per phase"
    );

    std::fs::write(root.join("a.rs"), "fn a() { 2; }\n").unwrap();
    let edited = ci_state::tree_key(&root, &root.join("target")).unwrap();
    assert!(
        !ci_state::is_green(&root.join("target"), "lint", &edited),
        "an edit voids the stamp"
    );
}

#[test]
fn a_stamp_past_its_maximum_age_is_ignored() {
    let root = repo("age");
    let key = ci_state::tree_key(&root, &root.join("target")).unwrap();
    let old = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        - ci_state::STAMP_MAX_AGE.as_secs()
        - 1;
    std::fs::create_dir_all(root.join("target/xtask-ci")).unwrap();
    std::fs::write(root.join("target/xtask-ci/lint"), format!("{old}\n{key}")).unwrap();
    assert!(!ci_state::is_green(&root.join("target"), "lint", &key));
}

#[test]
fn free_space_is_read_for_a_directory_that_does_not_exist_yet() {
    let root = scratch("df");
    let free = ci_state::free_bytes(&root.join("not/yet/created")).unwrap();
    assert!(free > 0);
}
