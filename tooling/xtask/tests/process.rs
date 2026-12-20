mod support;

use std::process::Command;
use std::time::{Duration, Instant};

use support::{family, grandchild_is_gone, scratch};
use xtask::process;

#[test]
fn a_step_past_its_deadline_is_killed_with_its_whole_process_group() {
    let pidfile = scratch("deadline").join("pid");
    let started = Instant::now();
    let error = process::run_with_deadline(&mut family(&pidfile), Duration::from_secs(1))
        .unwrap_err()
        .to_string();
    assert!(error.contains("step deadline"), "{error}");
    assert!(started.elapsed() < Duration::from_secs(10));
    assert!(
        grandchild_is_gone(&pidfile),
        "the grandchild outlived its step"
    );
}

#[test]
fn a_step_that_finishes_in_time_reports_its_exit_status() {
    let ok = process::run_with_deadline(&mut Command::new("true"), Duration::from_secs(5));
    assert!(ok.is_ok());
    let failed = process::run_with_deadline(&mut Command::new("false"), Duration::from_secs(5))
        .unwrap_err()
        .to_string();
    assert!(failed.contains("`false` failed"), "{failed}");
}

#[test]
fn a_background_child_dies_with_its_whole_process_group_when_dropped() {
    let pidfile = scratch("background").join("pid");
    let mut child = process::Background::spawn(&mut family(&pidfile)).unwrap();
    let until = Instant::now() + Duration::from_secs(5);
    while !std::fs::read_to_string(&pidfile).is_ok_and(|pid| !pid.trim().is_empty())
        && Instant::now() < until
    {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!child.exited());
    drop(child);
    assert!(
        grandchild_is_gone(&pidfile),
        "the grandchild outlived its guard"
    );
}

#[test]
#[expect(unsafe_code, reason = "edition 2024 makes `std::env::set_var` unsafe")]
fn a_lower_step_timeout_from_the_environment_wins_and_a_higher_one_is_clamped() {
    // One test owns the variable, so parallel tests never race on it.
    unsafe { std::env::set_var("XTASK_STEP_TIMEOUT", "30") };
    assert_eq!(process::step_deadline(), Duration::from_secs(30));
    unsafe { std::env::set_var("XTASK_STEP_TIMEOUT", "9000") };
    assert_eq!(process::step_deadline(), process::STEP_DEADLINE);
    unsafe { std::env::remove_var("XTASK_STEP_TIMEOUT") };
}

#[test]
fn captured_output_carries_stdout_stderr_and_a_failing_status_without_erroring() {
    let output = process::output_with_deadline(
        Command::new("sh").args(["-c", "echo out; echo err >&2; exit 2"]),
        Duration::from_secs(5),
    )
    .unwrap();
    assert_eq!(output.stdout, b"out\n");
    assert_eq!(output.stderr, b"err\n");
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn a_captured_step_past_its_deadline_is_killed_with_its_whole_process_group() {
    let pidfile = scratch("captured-deadline").join("pid");
    let started = Instant::now();
    let error =
        process::output_with_deadline(&mut family(&pidfile), Duration::from_secs(1)).unwrap_err();
    assert!(error.contains("deadline"), "{error}");
    assert!(started.elapsed() < Duration::from_secs(10));
    assert!(grandchild_is_gone(&pidfile));
}
