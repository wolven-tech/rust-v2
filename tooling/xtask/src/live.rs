//! `cargo xtask live` and `cargo xtask core`: the tests that need a running
//! AllSource Core, and the Core they run against.

use std::process::Command;
use std::time::Duration;

use crate::{Fallible, process, step};

/// The Core release the live checks and `cargo xtask core` are written against.
pub const CORE_VERSION: &str = "0.31.2";

/// The tests that need a live Core.
///
/// They are `#[ignore]`d, so `cargo test` skips them silently — which is
/// indistinguishable from passing. This is the command that actually runs them,
/// and it sets the four environment variables the README previously asked
/// people to export by hand.
///
/// Contract suite first: it asserts *which* Core behaviours everything else
/// relies on, so a broken assumption names itself instead of surfacing as a
/// confusing 404 in the slice.
pub fn live() -> Fallible {
    let core =
        std::env::var("ALLSOURCE_CORE_URL").unwrap_or_else(|_| "http://localhost:3900".to_string());

    step("Core reachable");
    let health = process::output_with_deadline(
        Command::new("curl").args(["-sf", "-m", "3", &format!("{core}/health")]),
        Duration::from_secs(10),
    )?;
    if !health.status.success() {
        return Err(format!(
            "no Core at {core}\n         start one with:\n           \
             ALLSOURCE_DATA_DIR=.allsource-data ALLSOURCE_DEV_MODE=true allsource-core\n         \
             or `meta dev`, which runs it for you"
        )
        .into());
    }
    println!("{}", String::from_utf8_lossy(&health.stdout));
    // An older Core on the same port fails the contract tests with assertions
    // that read as code defects (0.23 drops the per-entity sequence B18 needs).
    let version = serde_json::from_slice::<serde_json::Value>(&health.stdout)
        .ok()
        .and_then(|health| health["version"].as_str().map(str::to_string))
        .unwrap_or_default();
    if version != CORE_VERSION {
        return Err(format!(
            "the Core at {core} is version {version:?}; the live checks pin {CORE_VERSION}\n         \
             point ALLSOURCE_CORE_URL at a {CORE_VERSION} Core, or install it with:\n           \
             cargo install allsource-core --version {CORE_VERSION} --locked"
        )
        .into());
    }

    let env = [
        ("ALLSOURCE_CORE_URL", core.as_str()),
        ("ALLSOURCE_QUERY_URL", core.as_str()),
        ("ALLSOURCE_API_KEY", "dev"),
        (
            "JWT_SECRET",
            "dev-secret-key-that-is-at-least-32-characters-long",
        ),
    ];
    let cargo_test = |args: &[&str]| {
        process::run_with_deadline(
            Command::new("cargo").arg("test").args(args).envs(env),
            process::step_deadline(),
        )
    };

    step("Core contract");
    cargo_test(&[
        "-p",
        "rv2-allsource",
        "--test",
        "core_contract",
        "--",
        "--ignored",
        "--test-threads=1",
    ])?;

    step("vertical slice");
    cargo_test(&[
        "-p",
        "api",
        "--features",
        "allsource-auth",
        "--test",
        "vertical_slice",
        "--",
        "--ignored",
        "--nocapture",
        "--test-threads=1",
    ])?;

    step("one session across two instances");
    cargo_test(&[
        "-p",
        "api",
        "--features",
        "allsource-auth",
        "--test",
        "google_sign_in",
        "--",
        "--ignored",
        "--test-threads=1",
    ])?;

    println!("\n\x1b[1;32mlive checks passed\x1b[0m");
    Ok(())
}

/// How long Core gets to flush `.allsource-data` after SIGTERM before it is
/// killed.
const CORE_SHUTDOWN_GRACE: Duration = Duration::from_secs(5);

/// Run AllSource Core with the local dev settings.
///
/// `meta.toml` drives `meta dev` through this rather than invoking
/// `allsource-core` directly, because `meta doctor` probes every declared tool
/// with `--version` — and `allsource-core` has no such flag, so the probe
/// *starts a server* and doctor hangs forever. Routing through cargo, which
/// does answer `--version`, keeps doctor honest.
///
/// Core runs until it exits or xtask is signalled; on a signal it is stopped
/// with its process group, so it never outlives xtask holding :3900.
///
/// `ALLSOURCE_DEV_MODE` bypasses API-key auth. Local development only.
pub fn core() -> Fallible {
    let data_dir =
        std::env::var("ALLSOURCE_DATA_DIR").unwrap_or_else(|_| ".allsource-data".to_string());
    println!("Core on :3900, data in {data_dir}/ (dev mode: API-key auth bypassed)");

    let server = process::Background::spawn(
        Command::new("allsource-core")
            .env("ALLSOURCE_HOST", "127.0.0.1")
            .env("ALLSOURCE_PORT", "3900")
            .env("ALLSOURCE_DATA_DIR", &data_dir)
            .env("ALLSOURCE_DEV_MODE", "true"),
    )
    .map_err(|e| {
        format!("{e}. Install it with:\n           cargo install allsource-core --version {CORE_VERSION} --locked")
    })?;

    let status = server.wait_until_stopped(CORE_SHUTDOWN_GRACE)?;
    if !status.success() {
        return Err(format!("allsource-core exited: {status}").into());
    }
    Ok(())
}
