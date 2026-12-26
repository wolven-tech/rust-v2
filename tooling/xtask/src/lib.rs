//! The gate's library: every check and command `cargo xtask` dispatches to,
//! importable by the integration tests under `tests/`.

pub mod actions;
pub mod ci_state;
pub mod cloudflare;
pub mod cloudflare_assets;
pub mod cloudflare_receipt;
pub mod collection;
pub mod collection_art;
pub mod compose;
pub mod curl;
pub mod discovery;
pub mod dockerfile;
pub mod gates;
pub mod kit_colours;
pub mod kit_eval;
pub mod kit_prefixes;
pub mod kit_reach;
pub mod kit_scan;
pub mod live;
pub mod process;
pub mod protection;
pub mod release_html;
pub mod shadcn_gates;
pub mod ssg_render;
pub mod ssg_template;
pub mod styles;
pub mod walk;

use std::path::{Path, PathBuf};
use std::process::Command;

pub type Fallible<T = ()> = Result<T, Box<dyn std::error::Error>>;

/// The workspace root: `CARGO_MANIFEST_DIR` is `tooling/xtask`.
pub fn workspace_root() -> Fallible<PathBuf> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .ok_or_else(|| "xtask is not inside the workspace".into())
}

static CURRENT_STEP: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// Identify the failing check even when the whole gate runs locally.
pub fn step(name: &str) {
    if let Ok(mut current) = CURRENT_STEP.lock() {
        name.clone_into(&mut current);
    }
    println!("\n\x1b[1;36m── {name} ─────────────────────────────────────\x1b[0m");
}

/// The step most recently announced by [`step`].
pub fn current_step() -> String {
    CURRENT_STEP
        .lock()
        .map(|current| current.clone())
        .unwrap_or_default()
}

/// `program args…` with inherited stdio, under the step deadline.
pub fn run(program: &str, args: &[&str]) -> Fallible {
    process::run_with_deadline(Command::new(program).args(args), process::step_deadline())
}

/// `program args…` with output captured, under the step deadline, failing on a
/// non-zero exit. Returns stdout.
pub fn capture(command: &mut Command) -> Fallible<String> {
    let output = process::output_with_deadline(command, process::step_deadline())?;
    if !output.status.success() {
        return Err(format!(
            "`{}` failed: {}: {}",
            command.get_program().to_string_lossy(),
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        )
        .into());
    }
    Ok(String::from_utf8(output.stdout)?)
}
