# Coverage

Inspect actual results for the reviewed SHA. Match trigger, changed path, feature flags and assertions before assigning a bucket.

| Bucket | Meaning | Effect |
|---|---|---|
| **FIRES, covers it** | selected, and its scan root covers the changed paths | **DELEGATED** — the panel is barred from re-deriving anything in its remit |
| **FIRES, partially blind** | selected, but its scan root is narrower than its trigger | **REVIEWED.** A firing gate must never suppress a hole inside its own remit |
| **EXISTS, did not fire** | declared, remit touched, trigger missed it | hand-check: one command, exit-0 pass |
| **Nowhere, ever** | orphaned, or ungated | the panel's own beat |

## Declared checks

Repeat `git grep -nE 'pull_request|paths|schedule|workflow_dispatch|run:' -- .github/workflows`. Trace `git grep -nE 'fn |check\(|--|ignored' -- tooling/xtask/src/main.rs` through callees. The alias is in `.cargo/config.toml`.

| Trigger | Check and limit |
|---|---|
| CI PR, schedule or dispatch | `ci_lint` checks formatting and locked workspace Clippy with all targets/features and denied warnings. `ci_build` and `ci_test` use locked workspace defaults. Ignored tests and non-default runtime paths need separate evidence. |
| Same | `ci_verify` compares generated styles and ISA index. `no_predecessor` skips binary and excluded directories. Rust hue scanning targets apps and crates. CSS and eval checks have narrower roots. `wasm_boundary` compiles named packages and examines app dependency trees. Compiler success gives no interaction evidence. |
| Supply chain, path-filtered PR, schedule or dispatch | Inspect manifest, lock, toolchain, deny and workflow path list in `.github/workflows/deps.yml`. Lockfile inspection and cargo-deny cover dependency policy. Changes only to audit exceptions miss this filter. |
| Live Core, path-filtered PR or dispatch | `.github/workflows/live.yml` selects API, storage, auth, events, domain, xtask, lock and workflow paths. An A2UI-only change misses this trigger. `live` selects ignored `core_contract` and `vertical_slice` tests. |
| A2UI collection, path-filtered PR | `.github/workflows/collection.yml` stages a release, verifies artwork and exercises the collection in Chrome. Inspect its paths and confirm the job ran on the tested SHA. The check covers the local fixtures and kit navigation only. |
| Vendor check, schedule or dispatch | `.github/workflows/vendor-check.yml` checks upstream compatibility separately from PR validation. |
| Manual | `cargo xtask protection` checks live policy drift. A test of configured job names cannot establish enforcement. |

Compare `git grep -n -F '#[ignore' -- apps crates tooling` against workflow and runner target names. `two_instances_sharing_one_core_admit_one_session` in `apps/api/tests/google_sign_in.rs` is ignored and outside `live`. Review generated fixtures via `git grep -n 'fn ' -- crates/rv2-a2ui/tests crates/rv2-events/tests/golden.rs`. Rendering assertions alone do not exercise typing or dispatch.

## Authority footer

At census, `gh api repos/wolven-tech/rust-v2/branches/main/protection` returned 404 Branch not protected. `gh api repos/wolven-tech/rust-v2/rulesets` and `gh api repos/wolven-tech/rust-v2/rules/branches/main` returned empty arrays. CI was advisory despite the `check` context in `.github/branch-protection.json`. Rerun for the target repository and print current requirements or UNKNOWN if inaccessible.

Inspect `git rev-parse --git-path hooks` and list executable entries. This checkout resolved a machine hook directory with a message attribution check only, via `ls -la "$(git rev-parse --git-path hooks)"`. Read current hooks before assigning blocking authority.
