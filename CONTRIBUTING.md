# Contributing

## The short version

```bash
cargo xtask ci
```

That is the whole gate, and it runs on your machine. No GitHub Actions workflow
runs in this repository: every check runs locally, so a pull request carries no
CI result and its description says which head `cargo xtask ci` passed on. It
needs `cargo-deny` and `cargo-machete` installed
(`cargo install cargo-deny cargo-machete --locked`).

Each phase also runs alone and fits the five-minute ceiling on a warm build
directory:

| Phase | Command | What it runs |
|---|---|---|
| Lint | `cargo xtask ci lint` | rustfmt, no workflow on GitHub, Dockerfile inputs, supply chain (`cargo deny`, one lockfile), unused dependencies (`cargo machete`), clippy |
| Build | `cargo xtask ci build` | `cargo build --workspace` |
| Test | `cargo xtask ci test` | `cargo test --workspace` |
| Verify | `cargo xtask ci verify` | stylesheet freshness, source scans, the component index, the wasm32 boundary |

Each step is killed, with every process it started, past 285 seconds
(`XTASK_STEP_TIMEOUT` can lower it). A step that needs longer is a bug in the
step, not a reason to raise the limit.

Two things it does **not** cover, each for a stated reason:

| | Command | Why it is separate |
|---|---|---|
| Live Core | `cargo xtask live` | Needs a running AllSource Core |
| A2UI collection | `cargo xtask collection` | Release builds with `dx` 0.7.10, then a local Chrome; run it when `apps/web`, `rv2-a2ui*`, `rv2-ui` or the collection art changes |

## Before you change anything structural

Read [`docs/architecture/001-rust-v2-allsource-foundation.md`](docs/architecture/001-rust-v2-allsource-foundation.md).
The code records *what*; that document records *why*, as numbered decisions
(`D1`–`D21`), risks (`R*`) and open questions (`OQ-*`) that comments cite
directly. A comment saying "§2.2 trap 1" is pointing at a real paragraph.

If you overturn a decision, edit the decision. A code change that silently
contradicts a recorded one leaves the next person with two sources of truth and
no way to tell which won.

## Rules that are not negotiable, and what enforces each

| Rule | Enforced by |
|---|---|
| Events are append-only; fields may only be **added**, with `#[serde(default)]` | `crates/rv2-events/tests/golden/` — one captured payload per released version, all of which must still deserialize |
| Folders are pure and total: no clock, no network, no `unwrap()` on payload shape, idempotent `apply` | Review. A rebuild replays the whole store, so an impure folder produces a different answer each time |
| Nothing server-only is reachable from a Dioxus app | `cargo xtask ci`, by real cross-compile in both directions |
| No new HTTP dependency brings `native-tls` | `deny.toml` bans `openssl-sys` and `native-tls`. **Check the TLS feature of anything that speaks HTTP** — two dependencies here defaulted to native TLS, so treat it as the expectation |
| Every crate declares its layer and depends only on strictly lower ones | Review, and the crate-level doc comment on each `lib.rs` |
| An app writes no raw `button`, `input`, `select`, `textarea`, `h1`–`h4` or `a`; it uses the `rv2-ui` instruction, or marks the exception `isa-raw-ok: <why>` | `cargo xtask ci`, step `apps speak the kit` (UI7 in [`docs/architecture/003-ui-semantic-isa.md`](docs/architecture/003-ui-semantic-isa.md)) |
| A public `rv2-ui` component has an intent row in the Instructions table, and `docs/design-system/kit-index.{md,json}` is regenerated with it (`cargo run -p rv2-isa -- index --write`) | `cargo xtask ci`, step `component index is current` |
| A colour is named for its job, and `class` on a kit component carries layout only | `no hardcoded hues` for the first; review for the second (UI1, UI5) |
| Kit code reaches the DOM through web-sys, not `document::eval`, so it runs under `script-src 'self' 'wasm-unsafe-eval'`; the eval calls left may only fall | `cargo xtask ci`, step `the kit runs without eval` (`tooling/xtask/kit-eval-ratchet.txt`; `cargo xtask kit-eval --write` lowers it) |
| A background job is idempotent and safe to skip | Review. `rv2-jobs` runs **every job on every instance** — a job whose second concurrent execution is a defect does not belong there |
| A metric label has bounded cardinality | Review. Label by matched route, never by path or entity id |
| No GitHub Actions workflow runs a check that can run locally. Actions minutes are an organisation-wide budget shared by every product repository copied from this one; adding a workflow is the owner's spending decision | `cargo xtask ci lint`, step `no workflow runs on GitHub`: any `.github/workflows/*.yml` not in the closed, empty `ALLOWED` list in `tooling/xtask/src/actions.rs` fails it |
| `main` takes no force push or deletion, admins included, and requires no status check: no workflow reports one, so a required check would block every PR on a result that never arrives | GitHub branch protection, kept as data in `.github/branch-protection.json`. `cargo xtask protection` reports drift; an admin applies the file with `cargo xtask protection --apply`. A test fails if the file requires a check |
| The API image sees every workspace member | `cargo xtask ci lint`, step `the image sees every member`: `.dockerignore` is an allowlist, and every member and `[patch]` path must be in it |

## Adding a dependency

Ask, in order:

1. **Is it official?** `posthog-rs` is vendor-maintained. That is why it is a
   dependency rather than a hand-rolled HTTP client.
2. **What TLS does it default to?** See above.
3. **Is it used?** `cargo xtask ci lint` runs `cargo machete` over every member;
   `vendor/` keeps its upstream manifest and is not scanned.
4. **Which layer does it land in, and does that keep the WASM boundary?** A
   crate reachable from `apps/app` or `apps/web` cannot pull `tokio` with `net`,
   `reqwest`, or `getrandom`.
5. **Does it need a backing store this workspace does not have?** AllSource is
   the only datastore — there is no relational database and no Redis, and
   `cargo xtask ci` greps for the names of the ones this replaced. If a line of
   yours genuinely needs one of those words, mark it `predecessor-mention-ok`.

## Stylesheets

The compiled CSS is committed, so a fresh clone renders correctly with no build
step. After editing any Tailwind class — in an app **or** in `crates/rv2-ui` —
run `cargo xtask styles` and commit the result. `cargo xtask ci` fails if what is
committed has gone stale.

## Commits and pull requests

- One reviewable change per PR. The gate is fast; small PRs are cheap.
- The commit message says *why*. The diff already says what.
- If you find a defect while doing something else, fix it in its own commit.

## Tests

Prefer a test that would have caught the bug over a test that describes the
code. The suites here that have actually earned their keep are the ones that
assert a **behaviour of something external**:

- `crates/rv2-allsource/tests/core_contract.rs` — what AllSource Core genuinely
  does, `#[ignore]`d because it needs a live server. Every AllSource defect this
  codebase has hit was an assumption written in a comment and checked nowhere.
- `crates/rv2-events/tests/golden/` — that old events still decode.

Live tests **fail loudly** when Core is unreachable rather than skipping, because
a silently-skipped acceptance test is indistinguishable from a passing one.

## Reporting a security issue

See [`SECURITY.md`](SECURITY.md). Do not open a public issue.
