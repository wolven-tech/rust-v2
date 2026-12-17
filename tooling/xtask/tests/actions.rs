#[expect(dead_code)]
#[path = "../src/actions.rs"]
mod actions;

use std::path::{Path, PathBuf};

use actions::{ALLOWED, WORKFLOWS, unapproved};

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("xtask-actions-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join(WORKFLOWS)).unwrap();
    root
}

#[test]
fn the_repository_runs_no_unapproved_workflow() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert_eq!(unapproved(&root).unwrap(), Vec::<String>::new());
}

#[test]
fn no_workflow_is_approved() {
    assert!(ALLOWED.is_empty(), "{ALLOWED:?}");
}

#[test]
fn an_added_workflow_is_reported_in_either_spelling() {
    let root = scratch("added");
    std::fs::write(root.join(WORKFLOWS).join("deps.yml"), "on: pull_request\n").unwrap();
    std::fs::write(root.join(WORKFLOWS).join("ci.yaml"), "on: pull_request\n").unwrap();
    assert_eq!(unapproved(&root).unwrap(), ["ci.yaml", "deps.yml"]);
}

#[test]
fn a_file_that_is_not_a_workflow_is_ignored() {
    let root = scratch("readme");
    std::fs::write(root.join(WORKFLOWS).join("README.md"), "notes\n").unwrap();
    assert_eq!(unapproved(&root).unwrap(), Vec::<String>::new());
}

#[test]
fn a_repository_without_the_directory_has_nothing_to_report() {
    let root = std::env::temp_dir().join(format!("xtask-actions-none-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(unapproved(&root).unwrap(), Vec::<String>::new());
}
