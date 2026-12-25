//! Compiles each app's Tailwind stylesheet, and rv2-shadcn's own.
//!
//! ## Why this exists
//!
//! `dx` 0.7 is documented as auto-detecting Tailwind, but `dx build` and
//! `dx bundle` only **copy** `assets/tailwind.css` into the bundle. Shipping the
//! uncompiled source — a single `@import "tailwindcss";` line the browser
//! cannot resolve — produced a 23-byte stylesheet and a completely unstyled
//! site, while every command still reported success. Nothing in the build
//! catches that, which is why this step is explicit and why it asserts on the
//! output size at the end.
//!
//! ## Why the standalone binary
//!
//! Tailwind's npm CLI needs `tailwindcss` resolvable from `node_modules`, which
//! would put a `package.json` and a JS package manager back into a workspace
//! whose whole point is not having one. The standalone release is a single
//! self-contained executable with the engine inside it: no `package.json`, no
//! lockfile, nothing added to the repo. It is a build tool fetched on demand,
//! the same way `dx` is — not a dependency of the produced artifact.
//!
//! ## Why `@source` matters
//!
//! Tailwind cannot discover Rust files by itself. Each app's `input.css` names
//! the directories holding class strings, and that list **must** include
//! `crates/rv2-ui` — otherwise every class used only by the component kit is
//! tree-shaken out and the components render unstyled while the app's own
//! classes work, which is a genuinely confusing failure to debug.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use crate::{Fallible, process, workspace_root};

/// Pinned rather than `latest`: an unpinned build tool means the stylesheet can
/// change without a single line of this repo changing.
const TAILWIND_VERSION: &str = "v4.3.3";

/// SHA-256 of each platform's standalone binary for [`TAILWIND_VERSION`],
/// from that release's `sha256sums.txt`. Bump together with the version.
const TAILWIND_SHA256: &[(&str, &str)] = &[
    (
        "macos-arm64",
        "cdf646702987a743464dff4d9c60fd4480d1c1e73dd819a9a67f1078815dce9d",
    ),
    (
        "macos-x64",
        "7922e0953f2110c05976e3bf58f14e643d90427575e766b7d433f5f80cbee7e1",
    ),
    (
        "linux-arm64",
        "55fd0b241214eff3de1e8ee4f22796662f2d2e7a49bcfca7477cfd0bac398195",
    ),
    (
        "linux-x64",
        "dc61b3ac6b8c9ca874c0cc4c57b2409791a64c5540404ca5f5367360babc313a",
    ),
];

/// The pinned digest for `platform` (`macos-arm64`, `linux-x64` …).
pub fn expected_digest(platform: &str) -> Option<&'static str> {
    TAILWIND_SHA256
        .iter()
        .find(|(name, _)| *name == platform)
        .map(|(_, digest)| *digest)
}

/// Checks `binary` against `expected`. On a mismatch the file is deleted, so
/// the next run downloads it again, and the error names both digests.
pub fn verify_digest(binary: &Path, expected: &str) -> Fallible {
    use sha2::{Digest, Sha256};
    let actual: String = Sha256::digest(std::fs::read(binary)?)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if actual == expected {
        return Ok(());
    }
    let _ = std::fs::remove_file(binary);
    Err(format!(
        "{} does not match the pinned Tailwind {TAILWIND_VERSION} digest and was deleted\n         \
         expected {expected}\n         actual   {actual}\n         \
         retry the download, or update the pin in tooling/xtask/src/styles.rs together with the version",
        binary.display()
    )
    .into())
}

fn platform() -> Fallible<&'static str> {
    Ok(match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => "macos-arm64",
        ("macos", "x86_64") => "macos-x64",
        ("linux", "aarch64") => "linux-arm64",
        ("linux", "x86_64") => "linux-x64",
        (os, arch) => return Err(format!("no standalone Tailwind build for {os}/{arch}").into()),
    })
}

/// Below this, the output is the uncompiled `@import` line or an empty file
/// rather than a real stylesheet. The failure this guards against is silent, so
/// the guard has to be explicit.
const MIN_PLAUSIBLE_CSS_BYTES: u64 = 2_048;

/// One Tailwind run: an input and the committed file it compiles to, both
/// relative to the workspace root.
struct Target {
    name: &'static str,
    input: &'static str,
    output: &'static str,
}

/// Each app's sheet, then `rv2-shadcn`'s two (ADR 006): the crate compiles its
/// own `sh:`-prefixed utilities, so a bet that depends on it by git gets styles
/// without naming the crate in its own Tailwind input.
const TARGETS: &[Target] = &[
    Target {
        name: "web",
        input: "apps/web/assets/input.css",
        output: "apps/web/assets/tailwind.css",
    },
    Target {
        name: "app",
        input: "apps/app/assets/input.css",
        output: "apps/app/assets/tailwind.css",
    },
    Target {
        name: "shadcn",
        input: "crates/rv2-shadcn/assets/input.css",
        output: "crates/rv2-shadcn/assets/shadcn.css",
    },
    Target {
        name: "shadcn-base",
        input: "crates/rv2-shadcn/assets/base-input.css",
        output: "crates/rv2-shadcn/assets/shadcn-base.css",
    },
];

/// One compiled stylesheet.
pub struct Stylesheet {
    pub app: &'static str,
    /// Where it was written — which is not the committed path when `compile`
    /// was given an `out_dir`.
    pub path: PathBuf,
    pub bytes: u64,
}

/// Compile every stylesheet in place. Returns the byte size per target.
pub fn build() -> Fallible<Vec<(&'static str, u64)>> {
    Ok(compile(None)?
        .into_iter()
        .map(|sheet| (sheet.app, sheet.bytes))
        .collect())
}

/// Where the committed stylesheet for a target lives.
pub fn committed(root: &Path, name: &str) -> PathBuf {
    TARGETS
        .iter()
        .find(|target| target.name == name)
        .map_or_else(|| root.join("apps"), |target| root.join(target.output))
}

/// Compile every stylesheet, optionally somewhere other than in place.
///
/// `out_dir` exists so the freshness check can compile *without touching the
/// working tree*. The check used to overwrite the committed files and restore
/// them on mismatch, which meant the one command whose job is to verify nothing
/// changed was itself the command most likely to leave a dirty tree — a panic
/// or a Ctrl-C between the write and the restore did exactly that.
pub fn compile(out_dir: Option<&Path>) -> Fallible<Vec<Stylesheet>> {
    let root = workspace_root()?;
    let binary = ensure_tailwind(&root)?;
    let mut sizes = Vec::new();

    if let Some(dir) = out_dir {
        std::fs::create_dir_all(dir)?;
    }

    for target in TARGETS {
        let input = root.join(target.input);
        let output = match out_dir {
            Some(out) => out.join(format!("{}.css", target.name)),
            None => root.join(target.output),
        };

        if !input.exists() {
            return Err(format!(
                "{} has no {} — Tailwind needs a source file naming its @source globs",
                target.name, target.input
            )
            .into());
        }

        process::run_with_deadline(
            Command::new(&binary).current_dir(&root).args([
                "-i",
                input.to_str().unwrap(),
                "-o",
                output.to_str().unwrap(),
                "--minify",
            ]),
            process::step_deadline(),
        )
        .map_err(|error| format!("tailwindcss failed for {}: {error}", target.name))?;

        let bytes = std::fs::metadata(&output)?.len();
        if bytes < MIN_PLAUSIBLE_CSS_BYTES {
            return Err(format!(
                "{} produced only {bytes} bytes of CSS. That is the uncompiled source, not a \
                 stylesheet — check the @source globs in {}",
                target.name,
                input.display()
            )
            .into());
        }

        sizes.push(Stylesheet {
            app: target.name,
            path: output,
            bytes,
        });
    }

    Ok(sizes)
}

/// Fetches the standalone CLI into `target/` on first use.
///
/// `target/` rather than the repo: it is already gitignored, so a platform
/// binary can never be committed by accident. The file name carries the
/// version, so bumping [`TAILWIND_VERSION`] fetches the new binary instead of
/// reusing the old one, and the download lands under a `.part` name first, so
/// an interrupted fetch never leaves a file that passes for the binary.
fn ensure_tailwind(root: &Path) -> Fallible<PathBuf> {
    let binary = root.join(format!("target/tailwindcss-{TAILWIND_VERSION}"));
    let platform = platform()?;
    let expected = expected_digest(platform)
        .ok_or_else(|| format!("no pinned Tailwind {TAILWIND_VERSION} digest for {platform}"))?;
    if binary.is_file() {
        verify_digest(&binary, expected)?;
        return Ok(binary);
    }

    let url = format!(
        "https://github.com/tailwindlabs/tailwindcss/releases/download/{TAILWIND_VERSION}/tailwindcss-{platform}"
    );
    println!("fetching {url}");

    std::fs::create_dir_all(root.join("target"))?;
    let partial = binary.with_extension("part");
    process::run_with_deadline(
        Command::new("curl").args([
            "-sL",
            "--fail",
            "--max-time",
            "120",
            "-o",
            partial.to_str().unwrap(),
            &url,
        ]),
        Duration::from_secs(130),
    )
    .map_err(|error| format!("could not download {url}: {error}"))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&partial, std::fs::Permissions::from_mode(0o755))?;
    }
    verify_digest(&partial, expected)?;
    std::fs::rename(&partial, &binary)?;

    Ok(binary)
}
