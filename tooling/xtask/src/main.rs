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
//! - `cargo xtask ci` — every phase below, in order. Each phase also runs alone,
//!   and each fits the 5-minute ceiling on a warm build directory:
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
    Fallible, actions, cloudflare, cloudflare_receipt, collection, compose, discovery, dockerfile,
    gates, kit_colours, kit_eval, kit_prefixes, kit_reach, live, process, protection, run,
    shadcn_gates, step, styles, workspace_root,
};

const USAGE: &str = "usage: cargo xtask <ci [lint|build|test|verify]|compose|styles|kit-eval [--write]|kit-reach [--islands <dir>] <path>...|wasm|live|collection|core|stage-web|stage-cloudflare [web|app]|prepare-cloudflare [web|app]|receipt-cloudflare <release|rollback> <source.json> <version-id> <wrangler-config>|stage-app|indexnow|protection [--apply]>";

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

fn ci(phase: Option<&str>) -> Fallible {
    match phase {
        Some("lint") => ci_lint(),
        Some("build") => ci_build(),
        Some("test") => ci_test(),
        Some("verify") => ci_verify(),
        Some(_) => Err("usage: cargo xtask ci [lint|build|test|verify]".into()),
        None => {
            ci_lint()?;
            ci_build()?;
            ci_test()?;
            ci_verify()?;
            println!("\n\x1b[1;32mall checks passed\x1b[0m");
            Ok(())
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
