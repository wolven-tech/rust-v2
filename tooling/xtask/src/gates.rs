//! The gate's checks that are not their own module: supply chain, unused
//! dependencies, source scans, stylesheet freshness and the wasm32 boundary.

use std::collections::BTreeSet;
use std::process::Command;

use crate::{Fallible, capture, process, run, styles, workspace_root};

/// RustSec advisories, bans, licences and sources for every member.
///
/// A new advisory or a yanked release arrives without any change here, so this
/// runs on every gate rather than only when a manifest changes. One root
/// `Cargo.lock` covers the whole workspace only while no member carries its own:
/// rust-v1 checked one crate's lockfile and six advisories in another sat
/// unnoticed, including a quinn-proto remote memory exhaustion.
pub fn supply_chain() -> Fallible {
    let files = capture(Command::new("git").current_dir(workspace_root()?).args([
        "ls-files",
        "--cached",
        "--others",
        "--exclude-standard",
        "*Cargo.lock",
    ]))?;
    let nested: Vec<_> = files
        .lines()
        .filter(|path| *path != "Cargo.lock")
        .map(str::to_string)
        .collect();
    if !nested.is_empty() {
        return Err(format!(
            "nested lockfile(s), which the root check does not cover: {}",
            nested.join(", ")
        )
        .into());
    }

    let installed = process::output_with_deadline(
        Command::new("cargo").args(["deny", "--version"]),
        process::step_deadline(),
    )
    .is_ok_and(|out| out.status.success());
    if !installed {
        return Err("cargo-deny is not installed: cargo install cargo-deny --locked".into());
    }
    run(
        "cargo",
        &[
            "deny",
            "--log-level",
            "error",
            "check",
            "advisories",
            "bans",
            "licenses",
            "sources",
        ],
    )
}

/// Every member's declared dependencies are used.
///
/// `vendor/` is left out by naming the scanned roots: the vendored better-auth
/// keeps its upstream manifest verbatim (its PROVENANCE.md), unused entries
/// included, and is excluded from the workspace anyway.
pub fn unused_dependencies() -> Fallible {
    // `cargo xtask` runs under `cargo run`, which exports CARGO_PKG_NAME; with it
    // set, cargo-machete 0.9 reads its own argv ("machete", "--version") as paths.
    let machete = |args: &[&str]| {
        let mut command = Command::new("cargo");
        command
            .arg("machete")
            .args(args)
            .env_remove("CARGO_PKG_NAME");
        command
    };
    let probe =
        process::output_with_deadline(&mut machete(&["--version"]), process::step_deadline());
    if !probe.as_ref().is_ok_and(|out| out.status.success()) {
        let detail = probe.map_or_else(
            |err| err,
            |out| String::from_utf8_lossy(&out.stderr).trim().to_string(),
        );
        return Err(format!(
            "cargo-machete is not runnable ({detail}): cargo install cargo-machete --locked"
        )
        .into());
    }
    process::run_with_deadline(
        &mut machete(&["apps", "crates", "tooling"]),
        process::step_deadline(),
    )
}

/// `git grep` that reports its matches, telling "no match" (exit 1) apart from
/// a failure (exit 2 and above), which would otherwise read as a clean scan.
fn git_grep(args: &[&str]) -> Fallible<String> {
    let output = process::output_with_deadline(
        Command::new("git")
            .current_dir(workspace_root()?)
            .arg("grep")
            .args(args),
        process::step_deadline(),
    )?;
    match output.status.code() {
        Some(0) => Ok(String::from_utf8_lossy(&output.stdout).into_owned()),
        Some(1) => Ok(String::new()),
        _ => Err(format!(
            "git grep failed: {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        )
        .into()),
    }
}

/// Every colour names its job, in every app and in the shared kit.
///
/// Every app defines the same token names against its own palette, and a
/// product may ship a dark one. A class naming a hue is therefore correct in at
/// most one theme: `bg-white` on a component in `rv2-ui` drew a white card on a
/// dark page for as long as nothing checked.
///
/// This lives here rather than as a test in one app because it is a scan over
/// source text. As a test it needed that app's test binary to compile before it
/// could read a string, and it could only reach the files that app owned —
/// which is how the other apps and seven of the kit's files stayed unscanned. A
/// grep needs neither.
///
/// Bare `white` and `black` are included. They carry no shade, so a pattern
/// built from `{palette}-{shade}` cannot see them, and `bg-white` was the
/// spelling that actually shipped.
pub fn no_hardcoded_hues() -> Fallible {
    const PALETTES: &str = "slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|\
                            emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose";
    const SHADES: &str = "50|100|200|300|400|500|600|700|800|900|950";
    const PREFIXES: &str = "bg|text|border|ring|fill|stroke|from|to|via|divide|outline|shadow|\
                            decoration|placeholder|caret|accent";

    let pattern = format!("({PREFIXES})-(({PALETTES})-({SHADES})|white|black)");

    // Tracked files only, like `no_predecessor`.
    let matches = git_grep(&[
        "-InE",
        &pattern,
        "--",
        ":(glob)apps/**/*.rs",
        ":(glob)crates/**/*.rs",
    ])?;

    let offenders: Vec<_> = matches
        .lines()
        .filter(|line| !line.contains(HUE_OPT_OUT))
        .map(str::to_string)
        .collect();

    if !offenders.is_empty() {
        eprintln!("{}", offenders.join("\n"));
        return Err(format!(
            "a colour is named by its hue rather than its job\n         \
             the token names are in each app's assets/input.css\n         \
             if a line genuinely needs the word, mark it `{HUE_OPT_OUT}`"
        )
        .into());
    }
    println!("clean");
    Ok(())
}

/// The compiled stylesheets are committed, so a fresh clone renders correctly
/// without a build step. The cost of that is they can go stale: edit a
/// component's classes, forget `cargo xtask styles`, and the committed CSS no
/// longer matches the source with nothing to notice.
///
/// Same shape as `cargo fmt --check` — regenerate, compare, fail on a
/// difference.
///
/// It compiles into `target/style-check/` rather than over the committed files.
/// The first version wrote in place and restored the originals when they
/// differed, which made the one command whose entire job is "verify nothing
/// changed" also the command most likely to leave a dirty tree: a panic, a
/// failing second app, or a Ctrl-C between the write and the restore all left
/// generated CSS staged over the committed CSS.
pub fn styles_are_current() -> Fallible {
    let root = workspace_root()?;
    let scratch = root.join("target/style-check");

    let mut stale = Vec::new();
    for sheet in styles::compile(Some(&scratch))? {
        let committed = styles::committed(&root, sheet.app);
        if std::fs::read(&committed).unwrap_or_default() != std::fs::read(&sheet.path)? {
            stale.push(committed.display().to_string());
        }
    }

    if !stale.is_empty() {
        return Err(format!(
            "stale stylesheet(s): {}\n         run `cargo xtask styles` and commit the result",
            stale.join(", ")
        )
        .into());
    }
    println!("stylesheets match their sources");
    Ok(())
}

/// The marker a line may carry to opt out of [`no_predecessor`].
///
/// The check is a blunt grep for three words, and a blunt grep cannot tell a
/// dependency from a sentence *about* a dependency. Without an escape hatch,
/// writing "we do not use Postgres" in a design doc fails the gate with no way
/// to say "I meant that" — and the usual outcome of an unarguable check is that
/// somebody deletes the check.
///
/// It is deliberately ugly and deliberately per-line: an opt-out that is easy
/// to apply broadly stops being an exception.
const PREDECESSOR_OPT_OUT: &str = "predecessor-mention-ok";

/// The marker a line may carry to opt out of [`no_hardcoded_hues`].
///
/// Same reasoning as [`PREDECESSOR_OPT_OUT`], and the scan's own test fixtures
/// are the case that forced it: a test asserting that `bg-white` is reported
/// has to contain the string `bg-white`.
const HUE_OPT_OUT: &str = "hue-scan-ok";

/// No trace of the predecessor stack, anywhere, documentation included.
///
/// This needed allow-listed exceptions while a migration binary existed to read
/// the old database. It does not any more, so it is the strict form: zero
/// matches, no exclusions beyond build output, this tool's own source (which
/// necessarily contains the words it searches for), and any line explicitly
/// marked with [`PREDECESSOR_OPT_OUT`].
pub fn no_predecessor() -> Fallible {
    let matches = git_grep(&[
        // Tracked files only: a local graph export, log or tracker store
        // that quotes this tool's source is nobody's to mark.
        //
        // `-I` skips binary files, and the reason is the opt-out rather
        // than taste: the only remedy this check offers is a
        // `predecessor-mention-ok` marker on the offending LINE, and a
        // binary file has no line anyone can mark. A binary match is
        // therefore unactionable by this check's own instructions, so
        // failing on one leaves no way forward except deleting the file or
        // deleting the check. It has already happened once, against a
        // task-tracker's compressed event store that had recorded a bead
        // describing this very grep.
        "-InE",
        "supabase|postgres|pg2events",
        "--",
        ".",
        ":!tooling/xtask",
    ])?;

    let offenders: Vec<_> = matches
        .lines()
        .filter(|line| !line.contains(PREDECESSOR_OPT_OUT))
        .filter(|line| {
            let mut parts = line.splitn(3, ':');
            let file = parts.next().unwrap_or("");
            let _ = parts.next();
            let text = parts.next().unwrap_or("").trim();
            // Preserve licensed upstream source; cargo-deny bans the unused adapter.
            !matches!(
                (file, text),
                ("vendor/better-auth/src/lib.rs", "#[cfg(feature = \"sqlx-postgres\")]")
                    | ("vendor/better-auth/Cargo.toml", "sqlx-postgres = [\"dep:sqlx\", \"better-auth-core/sqlx-postgres\"]")
                    | ("vendor/better-auth/Cargo.toml", "sqlx = { version = \"0.8\", optional = true, features = [\"runtime-tokio-rustls\", \"postgres\", \"chrono\", \"uuid\", \"json\"] }")
                    | ("vendor/better-auth/README.md", "| `sqlx-postgres` | PostgreSQL database support via SQLx |")
                    | ("vendor/better-auth/README.md", "cargo run --example postgres_usage --features sqlx-postgres")
            )
        })
        .map(str::to_string)
        .collect();

    if !offenders.is_empty() {
        eprintln!("{}", offenders.join("\n"));
        return Err(format!(
            "a reference to the predecessor stack is present\n         \
             if a line genuinely needs the word, mark it `{PREDECESSOR_OPT_OUT}`"
        )
        .into());
    }
    println!("clean");
    Ok(())
}

/// Members that must cross-compile to `wasm32-unknown-unknown`.
pub const WASM_SAFE: &[&str] = &[
    "rv2-events",
    "rv2-domain",
    "rv2-ai",
    "rv2-api-types",
    "rv2-a2ui",
    "rv2-a2ui-dioxus",
    "rv2-ui",
    "rv2-affect",
    "rv2-kit",
    "rv2-shadcn",
    "rv2-gallery",
    "rv2-client",
    "app",
    "web",
];

/// Members that must not be reachable from either app.
pub const SERVER_ONLY: &[&str] = &["rv2-allsource", "rv2-shared", "rv2-analytics", "rv2-jobs"];

/// Native members bound by neither rule: the server and the tooling.
pub const NATIVE: &[&str] = &["api", "rv2-isa", "xtask"];

/// Members on none of the three lists. A new member must be placed on one, or
/// it is silently outside the boundary in both directions.
pub fn unclassified<'a>(members: impl IntoIterator<Item = &'a str>) -> BTreeSet<&'a str> {
    members
        .into_iter()
        .filter(|name| ![WASM_SAFE, SERVER_ONLY, NATIVE].concat().contains(name))
        .collect()
}

/// §2.2, "the single most dangerous line in this workspace", in both
/// directions: the WASM-safe crates must cross-compile, and the server-only
/// crates must not be reachable from the apps.
pub fn wasm_boundary() -> Fallible {
    let metadata: serde_json::Value =
        serde_json::from_str(&capture(Command::new("cargo").args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
        ]))?)?;
    let members: Vec<&str> = metadata["packages"]
        .as_array()
        .ok_or("cargo metadata has no packages")?
        .iter()
        .filter_map(|package| package["name"].as_str())
        .collect();
    let unplaced = unclassified(members);
    if !unplaced.is_empty() {
        return Err(format!(
            "workspace member(s) on no boundary list: {unplaced:?}\n         \
             add each to WASM_SAFE, SERVER_ONLY or NATIVE in tooling/xtask/src/gates.rs"
        )
        .into());
    }

    let mut check = vec!["check", "--target", "wasm32-unknown-unknown"];
    for krate in WASM_SAFE {
        check.extend(["-p", krate]);
    }
    run("cargo", &check)?;

    // One `cargo tree` per app, not one per (app, crate) pair. The tree depends
    // only on the app, so the nested loop this replaced ran the same two
    // commands five times each — ten resolutions for two distinct answers, on
    // every gate run.
    for wasm_app in ["app", "web"] {
        let tree = capture(Command::new("cargo").args([
            "tree",
            "--target",
            "wasm32-unknown-unknown",
            "-p",
            wasm_app,
            "--prefix",
            "none",
        ]))?;

        for server_crate in SERVER_ONLY {
            let reachable = tree
                .lines()
                .any(|line| line.starts_with(&format!("{server_crate} v")));
            if reachable {
                return Err(
                    format!("{wasm_app} depends on the server-only crate {server_crate}").into(),
                );
            }
        }
    }
    println!("boundary holds in both directions");
    Ok(())
}
