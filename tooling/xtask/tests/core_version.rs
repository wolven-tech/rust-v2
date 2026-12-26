use xtask::live::{CORE_VERSION, version_problem};

#[test]
fn a_core_older_than_the_pin_is_named_with_its_version() {
    let problem = version_problem(br#"{"status":"healthy","version":"0.23.0"}"#, "the Core")
        .expect("0.23.0 is not the pin");
    assert!(problem.contains(r#"version "0.23.0""#), "{problem}");
    assert!(problem.contains(CORE_VERSION), "{problem}");
}

#[test]
fn the_pinned_core_passes() {
    let health = format!(r#"{{"status":"healthy","version":"{CORE_VERSION}"}}"#);
    assert_eq!(version_problem(health.as_bytes(), "the Core"), None);
}

#[test]
fn a_health_body_without_a_version_is_refused() {
    assert!(version_problem(b"not json", "the Core").is_some());
    assert!(version_problem(br#"{"status":"healthy"}"#, "the Core").is_some());
}
