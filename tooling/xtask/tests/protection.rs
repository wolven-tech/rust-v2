#[expect(dead_code)]
#[path = "../src/protection.rs"]
mod protection;

use protection::{POLICY, drift, required_contexts};
use serde_json::{Value, json};

fn repo_file(path: &str) -> String {
    std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path),
    )
    .unwrap()
}

fn policy() -> Value {
    serde_json::from_str(&repo_file(POLICY)).unwrap()
}

fn live(contexts: &[&str], admins: bool) -> Value {
    json!({
        "required_status_checks": { "strict": false, "contexts": contexts },
        "enforce_admins": { "enabled": admins },
        "allow_force_pushes": { "enabled": false },
        "allow_deletions": { "enabled": false }
    })
}

fn unchecked(admins: bool) -> Value {
    json!({
        "enforce_admins": { "enabled": admins },
        "allow_force_pushes": { "enabled": false },
        "allow_deletions": { "enabled": false }
    })
}

#[test]
fn the_policy_requires_no_status_check_because_no_workflow_reports_one() {
    assert!(required_contexts(&policy()).is_empty());
}

#[test]
fn settings_matching_the_policy_have_no_drift() {
    assert!(drift(&policy(), Some(&unchecked(true))).is_empty());
}

#[test]
fn an_unprotected_branch_is_drift() {
    assert_eq!(drift(&policy(), None), ["main is not protected"]);
}

#[test]
fn a_leftover_required_check_and_an_admin_bypass_are_each_reported() {
    let problems = drift(&policy(), Some(&live(&["check"], false)));
    assert_eq!(problems.len(), 3, "{problems:?}");
    assert!(problems[0].starts_with("required checks"));
    assert!(problems[1].starts_with("strict"));
    assert!(problems[2].starts_with("enforce_admins"));
}
