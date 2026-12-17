//! Its own test binary: a stop request is process-wide, so it must not share a
//! process with the deadline tests.

#[expect(dead_code)]
#[path = "../src/process.rs"]
mod process;

mod support;

use std::time::{Duration, Instant};

#[test]
fn a_signalled_xtask_kills_the_running_step_and_its_children() {
    let pidfile = support::scratch("signal").join("pid");
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(500));
        process::request_stop();
    });
    let started = Instant::now();
    let error = process::run_with_deadline(&mut support::family(&pidfile), Duration::from_secs(60))
        .unwrap_err()
        .to_string();
    assert!(error.contains("interrupted"), "{error}");
    assert!(started.elapsed() < Duration::from_secs(10));
    assert!(support::grandchild_is_gone(&pidfile));
}
