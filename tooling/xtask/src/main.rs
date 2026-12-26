//! Development commands.
//!
//! ## Why this exists
//!
//! Before it, "will the gate pass?" took six commands — `cargo fmt`,
//! `cargo clippy`, `cargo test`, a wasm cross-compile, a `cargo tree` assertion
//! and two greps — and the honest answer for most people was "run it and find
//! out". A contributor could get `meta test` green and still be four failures
//! away from a green gate.
//!
//! `cargo xtask ci` is the whole gate, and it runs on the developer's machine:
//! no GitHub Actions workflow runs here (see `actions.rs`). Every child it
//! starts is owned and reaped by xtask, under a per-step deadline (see
//! `process.rs`).
//!
//! ## Commands
//!
//! - `cargo xtask ci` — every phase below, in order, skipping a phase already
//!   green on the same tree in the last six hours (`ci --fresh` runs them all;
//!   see `ci_state.rs`). Each phase also runs alone, always, and each fits the
//!   5-minute ceiling on a warm build directory:
//!   - `cargo xtask ci lint` — rustfmt, no workflow on GitHub, Dockerfile
//!     inputs, supply chain (`cargo deny`), unused dependencies
//!     (`cargo machete`), clippy.
//!   - `cargo xtask ci build` — the workspace build.
//!   - `cargo xtask ci test` — the workspace tests.
//!   - `cargo xtask ci verify` — source scans, the component index, the
//!     composition and SCREENS.md gates, the wasm32 boundary.
//! - `cargo xtask compose` — the composition and SCREENS.md gates alone
//!   (`rv2-isa compose --check`, `screens --check`), in seconds.
//! - `cargo xtask wasm` — the wasm32 boundary alone.
//! - `cargo xtask styles` — compile each app's Tailwind stylesheet.
//! - `cargo xtask kit-eval [--write]` — the kit's `document::eval` ratchet alone;
//!   `--write` lowers it to today's counts.
//! - `cargo xtask kit-reach [--islands <dir>] <path>…` — every kit file the
//!   given components reach, with its evals, raw HTML and URL sinks.
//! - `cargo xtask live` — run the tests that need a live Core.
//! - `cargo xtask collection` — build the public A2UI collection and test the
//!   staged site in Chrome.
//! - `cargo xtask core` — run AllSource Core with the dev settings.
//! - `cargo xtask stage-web` — validate and stage an SSG release bundle.
//! - `cargo xtask stage-cloudflare [web|app]`, `prepare-cloudflare [web|app]`,
//!   `receipt-cloudflare <release|rollback> <source.json> <version-id> <wrangler-config>`
//!   — the Cloudflare Workers static assets profile; `web` is the default.
//! - `cargo xtask stage-app` — validate and stage the CSR application bundle.
//! - `cargo xtask indexnow` — notify IndexNow after a successful deploy.
//! - `cargo xtask protection [--apply]` — compare `main`'s branch protection
//!   with `.github/branch-protection.json`, or apply it.
//!
//! Not covered here: the release bundle (slow, and `meta build` owns it).

use xtask::{
    Fallible, actions, ci_state, cloudflare, cloudflare_receipt, collection, compose, discovery,
    dockerfile, gates, kit_colours, kit_eval, kit_prefixes, kit_reach, live, process, protection,
    run, shadcn_gates, step, styles, workspace_root,
};

const USAGE: &str = "usage: cargo xtask <ci [lint|build|test|verify|--fresh]|compose|styles|kit-eval [--write]|kit-reach [--islands <dir>] <path>...|wasm|live|collection|core|stage-web|stage-cloudflare [web|app]|prepare-cloudflare [web|app]|receipt-cloudflare <release|rollback> <source.json> <version-id> <wrangler-config>|stage-app|indexnow|protection [--apply]>";

fn main() -> std::process::ExitCode {
    process::install_signal_handlers();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((task, rest)) = args.split_first() else {
        eprintln!("{USAGE}");
        return std::process::ExitCode::FAILURE;
    };
    let result = dispatch(task, rest);

    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("\n\x1b[31mfailed:\x1b[0m {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

/// The task's one optional flag: `Ok(true)` when given, an error for anything
/// else, so a typo (`--wirte`) is refused rather than silently running the
/// default mode.
fn flag(rest: &[String], name: &str) -> Fallible<bool> {
    match rest {
        [] => Ok(false),
        [only] if only == name => Ok(true),
        _ => Err(format!("unexpected argument(s): {}\n{USAGE}", rest.join(" ")).into()),
    }
}

fn no_args(rest: &[String]) -> Fallible {
    if rest.is_empty() {
        Ok(())
    } else {
        Err(format!("unexpected argument(s): {}\n{USAGE}", rest.join(" ")).into())
    }
}

/// The Cloudflare tasks' optional surface; `cloudflare_assets::Surface`
/// parses and refuses it.
fn surface(rest: &[String]) -> Fallible<Option<&str>> {
    match rest {
        [] => Ok(None),
        [only] => Ok(Some(only)),
        _ => Err(format!("unexpected argument(s): {}\n{USAGE}", rest.join(" ")).into()),
    }
}

fn dispatch(task: &str, rest: &[String]) -> Fallible {
    match task {
        "ci" => match rest {
            [] => ci(None),
            [phase] => ci(Some(phase)),
            _ => no_args(rest),
        },
        "compose" => no_args(rest).and_then(|()| compose::run(&workspace_root()?)),
        "styles" => no_args(rest).and_then(|()| {
            for (app, bytes) in styles::build()? {
                println!("{app}: {bytes} bytes");
            }
            Ok(())
        }),
        "kit-eval" => {
            let write = flag(rest, "--write")?;
            let root = workspace_root()?;
            if write {
                kit_eval::write(&root)
            } else {
                kit_eval::check(&root)
            }
        }
        "kit-reach" => kit_reach::run(&workspace_root()?, rest),
        "wasm" => no_args(rest).and_then(|()| gates::wasm_boundary()),
        "live" => no_args(rest).and_then(|()| live::live()),
        "collection" => no_args(rest).and_then(|()| collection::collection()),
        "core" => no_args(rest).and_then(|()| live::core()),
        "stage-web" => no_args(rest).and_then(|()| discovery::stage()),
        "stage-cloudflare" => surface(rest).and_then(cloudflare::stage),
        "prepare-cloudflare" => surface(rest).and_then(cloudflare::prepare),
        "receipt-cloudflare" => cloudflare_receipt::receipt(rest),
        "stage-app" => no_args(rest).and_then(|()| discovery::stage_app()),
        "indexnow" => no_args(rest).and_then(|()| discovery::notify_indexnow()),
        "protection" => {
            let apply = flag(rest, "--apply")?;
            protection::run(&workspace_root()?, apply)
        }
        other => Err(format!("unknown task: {other}\n{USAGE}").into()),
    }
}

/// The gate's phases, in the order a bare `ci` runs them.
type Phase = fn() -> Fallible;

const PHASES: [(&str, Phase); 4] = [
    ("lint", ci_lint),
    ("build", ci_build),
    ("test", ci_test),
    ("verify", ci_verify),
];

fn ci(phase: Option<&str>) -> Fallible {
    let root = workspace_root()?;
    let target = ci_state::target_dir(&root);
    match phase {
        Some("--fresh") => ci_all(&root, &target, true),
        Some(name) => {
            let (name, body) = PHASES
                .iter()
                .find(|(candidate, _)| *candidate == name)
                .ok_or("usage: cargo xtask ci [lint|build|test|verify|--fresh]")?;
            // A phase run alone always runs; it still stamps the tree, so a
            // later bare `ci` does not repeat it.
            let key = ci_state::tree_key(&root, &target).ok();
            run_phase(&target, name, *body, key.as_deref())
        }
        None => ci_all(&root, &target, false),
    }
}

/// Every phase, skipping one already green on this exact tree unless `fresh`.
fn ci_all(root: &std::path::Path, target: &std::path::Path, fresh: bool) -> Fallible {
    let key = match ci_state::tree_key(root, target) {
        Ok(key) => Some(key),
        Err(error) => {
            println!("xtask-ci: no tree key ({error}); every phase runs");
            None
        }
    };
    for (name, body) in PHASES {
        if !fresh
            && key
                .as_deref()
                .is_some_and(|key| ci_state::is_green(target, name, key))
        {
            println!(
                "xtask-ci: {name} skipped, already green on this tree (`ci --fresh` reruns it)"
            );
            continue;
        }
        run_phase(target, name, body, key.as_deref())?;
    }
    println!("\n\x1b[1;32mall checks passed\x1b[0m");
    Ok(())
}

/// One phase, bracketed by a line naming the machine's state before it and a
/// one-line verdict after it that a log watcher can match on.
fn run_phase(target: &std::path::Path, name: &str, body: Phase, key: Option<&str>) -> Fallible {
    println!(
        "xtask-ci: {name} starting, {}",
        ci_state::machine_line(target)
    );
    let started = std::time::Instant::now();
    let result = ci_state::check_disk(target).and_then(|()| body());
    let secs = started.elapsed().as_secs();
    match result {
        Ok(()) => {
            if let Some(key) = key {
                ci_state::mark_green(target, name, key)?;
            }
            println!("xtask-ci: {name} ok {secs}s");
            Ok(())
        }
        Err(error) => {
            let at = xtask::current_step();
            println!(
                "xtask-ci: {name} fail {secs}s at step \"{at}\"; rerun only this phase: cargo xtask ci {name}"
            );
            Err(error)
        }
    }
}

/// Cheapest first, so a formatting slip does not cost a compile to find.
fn ci_lint() -> Fallible {
    let root = workspace_root()?;

    step("rustfmt");
    run("cargo", &["fmt", "--all", "--", "--check"])?;

    step("no workflow runs on GitHub");
    actions::check(&root)?;

    step("the image sees every member");
    dockerfile::check(&root)?;

    step("supply chain");
    gates::supply_chain()?;

    step("no unused dependencies");
    gates::unused_dependencies()?;

    step("clippy");
    run(
        "cargo",
        &[
            "clippy",
            "--locked",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--",
            "-D",
            "warnings",
        ],
    )
}

fn ci_build() -> Fallible {
    step("build");
    run("cargo", &["build", "--locked", "--workspace"])
}

fn ci_test() -> Fallible {
    step("test");
    run("cargo", &["test", "--locked", "--workspace"])
}

fn ci_verify() -> Fallible {
    let root = workspace_root()?;

    step("stylesheets are current");
    gates::styles_are_current()?;

    step("no predecessor database");
    gates::no_predecessor()?;

    step("no hardcoded hues");
    gates::no_hardcoded_hues()?;

    step("no sh: classes outside rv2-shadcn");
    shadcn_gates::check_sh_tokens(&root)?;

    step("rv2-shadcn writes no raw HTML");
    shadcn_gates::check_no_raw_html(&root)?;

    step("kit stylesheet colours");
    kit_colours::check(&root)?;

    step("rv2-kit class blocks are owned once");
    kit_prefixes::check(&root)?;

    step("the kit runs without eval");
    kit_eval::check(&root)?;

    step("apps speak the kit");
    rv2_isa::isa::check(&root)?;

    step("component index is current");
    rv2_isa::index::check(&root)?;

    step("pages compose prebuilt screens and blocks");
    compose::run(&root)?;

    step("wasm32 boundary");
    gates::wasm_boundary()
}
