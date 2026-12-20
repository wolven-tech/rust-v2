//! `cargo xtask collection`: the public A2UI collection, built as a release and
//! driven in Chrome.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use crate::{Fallible, capture, discovery, process, run, step, workspace_root};

/// The identity the collection is staged under unless the caller sets its own.
/// A placeholder: `.test` is reserved (RFC 2606), so it can never name a real
/// product, yet passes the public-origin checks, which reject only `.invalid`,
/// `.example` and loopback hosts. A product sets its own `PUBLIC_*` values.
const PLACEHOLDER_IDENTITY: [(&str, &str); 6] = [
    ("PUBLIC_SITE_URL", "https://www.rv2-starter.test"),
    ("PUBLIC_APP_URL", "https://app.rv2-starter.test"),
    ("PUBLIC_PRODUCT_NAME", "rust-v2"),
    (
        "PUBLIC_PRODUCT_SUMMARY",
        "Explore A2UI controls and inspect the messages that render them.",
    ),
    (
        "PUBLIC_SOCIAL_IMAGE_URL",
        "https://www.rv2-starter.test/og.png",
    ),
    ("PUBLIC_DISCOVERY_RUNTIME", "hydrate"),
];

/// The browser test's npm modules, pinned.
const NODE_MODULES: [(&str, &str); 2] = [("playwright-core", "1.56.1"), ("axe-core", "4.10.2")];

/// Needs `dx` 0.7.10, Node and a local Chrome; the test page's npm modules are
/// installed under `target/collection-node`, outside the repository. Each build
/// is its own step, so each is held to the step deadline.
pub fn collection() -> Fallible {
    let root = workspace_root()?;
    let node = root.join("target/collection-node");

    let mut identity: BTreeMap<String, String> = PLACEHOLDER_IDENTITY
        .iter()
        .map(|(key, value)| {
            let value = std::env::var(key).unwrap_or_else(|_| value.to_string());
            (key.to_string(), value)
        })
        .collect();

    step("release tools");
    let dx = process::output_with_deadline(
        Command::new("dx").arg("--version"),
        process::step_deadline(),
    );
    if !dx.is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains("0.7.10")) {
        return Err(
            "dx 0.7.10 is required: cargo install dioxus-cli --version 0.7.10 --locked".into(),
        );
    }
    if node_modules_installed(&node) {
        println!("npm modules already installed at {}", node.display());
    } else {
        let node_dir = node.to_string_lossy().into_owned();
        let specs: Vec<String> = NODE_MODULES
            .iter()
            .map(|(name, version)| format!("{name}@{version}"))
            .collect();
        let mut args = vec![
            "install",
            "--prefix",
            &node_dir,
            "--ignore-scripts",
            "--no-save",
            "--no-package-lock",
        ];
        args.extend(specs.iter().map(String::as_str));
        run("npm", &args)?;
    }

    // Release profiles trimmed for a test build.
    let fast = |args: &[&str]| {
        process::run_with_deadline(
            Command::new("dx")
                .args(args)
                .envs(&identity)
                .env("CARGO_PROFILE_SERVER_RELEASE_OPT_LEVEL", "0")
                .env("CARGO_PROFILE_SERVER_RELEASE_LTO", "false")
                .env("CARGO_PROFILE_SERVER_RELEASE_CODEGEN_UNITS", "16")
                .env("CARGO_PROFILE_WASM_RELEASE_CODEGEN_UNITS", "32")
                .env("CARGO_PROFILE_WASM_RELEASE_LTO", "false"),
            process::step_deadline(),
        )
    };

    step("static page generator");
    fast(&[
        "build",
        "--package",
        "web",
        "--platform",
        "server",
        "--release",
        "--debug-symbols",
        "false",
        "--skip-assets",
    ])?;

    step("hydrated collection");
    fast(&[
        "build",
        "--package",
        "web",
        "--platform",
        "web",
        "--release",
        "--ssg",
        "--fullstack",
        "true",
        "--force-sequential",
        "true",
        "--debug-symbols",
        "false",
    ])?;

    step("release files");
    let last_modified = match std::env::var("PUBLIC_LAST_MODIFIED") {
        Ok(date) => date,
        Err(_) => {
            capture(
                Command::new("git")
                    .current_dir(&root)
                    .args(["log", "-1", "--format=%cs"]),
            )?
            .trim()
            .to_string()
        }
    };
    identity.insert("PUBLIC_LAST_MODIFIED".to_string(), last_modified);
    let config = discovery::DiscoveryConfig::from_lookup(|key| {
        identity
            .get(key)
            .cloned()
            .or_else(|| std::env::var(key).ok())
    })?;
    discovery::stage_with(&config)?;

    step("staged site in Chrome");
    process::run_with_deadline(
        Command::new("node")
            .arg(root.join("apps/web/tests/collection.browser.cjs"))
            .env(
                "PLAYWRIGHT_MODULE",
                node.join("node_modules/playwright-core"),
            )
            .env("AXE_PATH", node.join("node_modules/axe-core/axe.min.js")),
        process::step_deadline(),
    )?;

    println!("\n\x1b[1;32mcollection checks passed\x1b[0m");
    Ok(())
}

/// Whether every pinned module is already at its pinned version: a file read,
/// so a warm run makes no network round trip.
fn node_modules_installed(node: &Path) -> bool {
    NODE_MODULES.iter().all(|(name, version)| {
        std::fs::read(node.join("node_modules").join(name).join("package.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
            .is_some_and(|package| package["version"] == *version)
    })
}
