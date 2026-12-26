# Coverage

Inspect actual results for the reviewed SHA. Match trigger, changed path, feature flags and assertions before assigning a bucket.

| Bucket | Meaning | Effect |
|---|---|---|
| **FIRES, covers it** | selected, and its scan root covers the changed paths | **DELEGATED** — the panel is barred from re-deriving anything in its remit |
| **FIRES, partially blind** | selected, but its scan root is narrower than its trigger | **REVIEWED.** A firing gate must never suppress a hole inside its own remit |
| **EXISTS, did not fire** | declared, remit touched, trigger missed it | hand-check: one command, exit-0 pass |
| **Nowhere, ever** | orphaned, or ungated | the panel's own beat |

## Declared checks

No workflow runs on GitHub: `tooling/xtask/src/actions.rs` fails `ci lint` if any file appears under `.github/workflows`. Trace `git grep -n 'fn ci_\|step(' -- tooling/xtask/src/main.rs` through callees. The alias is in `.cargo/config.toml`.

| Trigger | Check and limit |
|---|---|
| `cargo xtask ci lint` | Formatting, the Actions gate, Dockerfile inputs, cargo-deny and one-lockfile, the vendor-bridge report, cargo machete (vendor ignored), and locked workspace Clippy with all targets/features and denied warnings. |
| `cargo xtask ci build` / `ci test` | Locked workspace defaults. Ignored tests and non-default runtime paths need separate evidence. |
| `cargo xtask ci verify` | Compares generated styles and ISA index. `no_predecessor` skips binary and excluded directories. Rust hue scanning targets apps and crates. CSS and eval checks have narrower roots. `wasm_boundary` compiles named packages and examines app dependency trees. Compiler success gives no interaction evidence. |
| `cargo xtask live` | Runs the ignored `core_contract` and `vertical_slice` tests against a running Core. Nothing triggers it automatically; confirm it ran on the tested SHA. |
| `cargo xtask collection` | Stages a release, verifies artwork and exercises the A2UI collection in local Chrome with dx 0.7.10. Covers the local fixtures and kit navigation only. |
| Manual | `cargo xtask protection` checks live policy drift. A test of configured job names cannot establish enforcement. |

Compare `git grep -n -F '#[ignore' -- apps crates tooling` against `cargo xtask ci` step and `live` target names. `two_instances_sharing_one_core_admit_one_session` in `apps/api/tests/suite/google_sign_in.rs` is ignored and outside `live`. Review generated fixtures via `git grep -n 'fn ' -- crates/rv2-a2ui/tests crates/rv2-events/tests/golden.rs`. Rendering assertions alone do not exercise typing or dispatch.

## Authority footer

At census, `gh api repos/wolven-tech/rust-v2/branches/main/protection` returned 404 Branch not protected. `gh api repos/wolven-tech/rust-v2/rulesets` and `gh api repos/wolven-tech/rust-v2/rules/branches/main` returned empty arrays. CI was advisory despite the `check` context in `.github/branch-protection.json`. Rerun for the target repository and print current requirements or UNKNOWN if inaccessible.

Inspect `git rev-parse --git-path hooks` and list executable entries. This checkout resolved a machine hook directory with a message attribution check only, via `ls -la "$(git rev-parse --git-path hooks)"`. Read current hooks before assigning blocking authority.
