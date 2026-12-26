# Orientation

For anyone — human or agent — arriving with no context. Read this first; it is
short on purpose and points at the things that are long.

## What this is

An all-Rust workspace whose only datastore is
[AllSource](https://github.com/all-source-os/all-source), an event-sourcing
database. There is no relational database anywhere in the data path, no
TypeScript, and no JavaScript package manager.

- `apps/api` — Axum HTTP API. The only server process.
- `apps/app` — Dioxus CSR SPA, the authenticated dashboard.
- `apps/web` — Dioxus marketing site.
- `crates/` — the shared graph: events, domain, grounded generative-AI
  contracts, DTOs, UI kit, client, AllSource integration, analytics, jobs.
- `tooling/xtask` — the gate.

## One command

```bash
cargo xtask ci
```

That is the whole gate, and it runs on your machine: no GitHub Actions workflow
runs here, and `cargo xtask ci lint` fails if one is added. Run it before you
believe anything you have changed works. It is: rustfmt, the no-workflow check,
the Dockerfile's inputs, supply chain (`cargo deny`), unused dependencies
(`cargo machete`), clippy, build, test, source scans, the component index, the
composition gate, and the wasm32 boundary in both directions. Each phase runs
alone and fits five minutes on a warm build directory: `cargo xtask ci lint`,
`ci build`, `ci test`, `ci verify`. xtask owns every process it starts: a step
past its deadline, or an xtask that is interrupted, takes its whole process
group with it.

`cargo xtask compose` is the composition gate alone (ADR 006): every routed
page mounts a prebuilt screen or block, and `docs/design/SCREENS.md` agrees
with the code. `.husky/pre-push` runs it on every push.

`cargo xtask live` runs the tests that need a running AllSource Core. Those tests
are `#[ignore]`d, so `cargo test` skips them **in silence** — which looks exactly
like passing. `cargo xtask collection` builds the public A2UI collection and
drives it in a local Chrome.

## The four things most likely to catch you out

**1. Reads must be tenant-scoped.** Core answers a query with no `tenant_id`
with `{"events":[],"count":0}` and **HTTP 200** — no error. A read path that
omits it silently returns nothing forever, which looks like "the write failed".
The SDK's own `QueryEventsParams` has no field for it; that is why
`crates/rv2-allsource/src/tenant_query.rs` exists. Use it.

**2. The WASM boundary is real and is enforced by cross-compile.** `rv2-events`,
`rv2-domain`, `rv2-ai`, `rv2-api-types`, `rv2-ui`, `rv2-affect`, `rv2-kit`,
`rv2-gallery`, `rv2-a2ui`, `rv2-a2ui-dioxus`, `rv2-client` and both apps compile to
`wasm32-unknown-unknown`. Nothing that pulls `reqwest`, `tokio` with `net`,
native TLS, or `getrandom` may be reachable from them. Server-only crates —
`rv2-allsource`, `rv2-shared`, `rv2-analytics`, `rv2-jobs` — are asserted
*unreachable* from the apps, not merely undeclared.

**3. Events are immutable forever.** Fields may only be added, each with
`#[serde(default)]`. `crates/rv2-events/tests/golden/` holds one captured payload
per released schema version and every one must keep deserializing. Anything not
expressible additively becomes a new wire type plus a new variant; the old
variant and its fold arm stay in the code permanently.

**4. New HTTP dependencies default to the wrong TLS.** `deny.toml` bans
`native-tls` and `openssl-sys`. `better-auth` defaults to native TLS and needed
`default-features = false` plus an explicit rustls feature. Assume the next
HTTP dependency does too.

## Where the *why* lives

`docs/architecture/001-rust-v2-allsource-foundation.md` — 20 numbered decisions
(`D1`–`D20`), risks (`R*`) and open questions (`OQ-*`).
`docs/architecture/002-generative-ai-contract.md` adds grounded-draft and runtime
boundaries (`AI1`–`AI5`).
`docs/architecture/003-ui-semantic-isa.md` is the UI instruction set
(`UI1`–`UI9`), and `docs/architecture/004-a2ui-surface.md` publishes a subset
of it as the A2UI catalog agents place surfaces from (`A2UI1`–`A2UI9`). Like
events, that catalog only grows: `crates/rv2-a2ui/catalog/released/v1.json` is
frozen and the live catalog must accept all of it. Code comments cite these
identifiers. **If you
overturn a decision, edit the decision** — a code change that silently
contradicts one leaves two sources of truth.

`docs/NEXT_BET_START.md` is the placement handoff: choose active versus parked
surfaces, specify the authoritative success/failure trace, keep idle static
hosts low-cost, and prove bespoke 3D assets before a new bet calls itself ready.

Also:

- `docs/README.md` — the index of every document, by folder.
- `docs/review/001-bootstrap-readiness.md` — an outside review of this repo as a
  foundation, and what was done about each finding.
- `docs/ledger/` — how the component kit got its scope, and which AllSource
  behaviours are asserted rather than assumed.
- `docs/design-system/README.md` — the four UI crates (`rv2-ui`, `rv2-kit`,
  `rv2-shadcn`, `rv2-affect`), one index over them and the composition gates:
  every routed page mounts a prebuilt screen or block, and
  `docs/design/SCREENS.md` agrees with the code (`cargo xtask compose`).
  Before writing RSX, `cargo run -p rv2-isa -- find "<intent>"`, then `show`
  and `related`; `.claude/skills/rv2-isa/SKILL.md` is the loop. `rv2-isa catalog` lists what
  an agent may place; `.claude/skills/rv2-a2ui/SKILL.md` is the loop for
  adding an agent surface.
- `CONTRIBUTING.md` — the rules and what enforces each.
- `.agents/skills/prove-it/SKILL.md` (also `.claude/skills/prove-it`) —
  an independent review of a change against its claims, coverage and
  end-to-end behaviour.

## House style, as observed

Comments say *why*, not what. Where a defect was fixed, the comment records the
defect — several of the sharpest comments in this codebase exist because someone
lost a day to the thing they describe. Test names are sentences describing the
behaviour under test. Docs state limitations plainly rather than omitting them:
a capability that is configured but absent is treated as worse than one that is
obviously missing.

## Observability is opt-in, and off by default

`LOG_FORMAT=json`, `METRICS_ADDR`, `OTEL_EXPORTER_OTLP_ENDPOINT`. Unset, each is
inert — no recorder, no exporter, no batching thread — so a fresh clone needs no
collector and pays for none of it. `metrics` is a facade, so instrumentation in
the code is free when nothing is recording rather than being feature-gated.

Two rules if you touch it: label HTTP metrics by the **matched route**, never
the request path (one time series per uuid otherwise), and remember the OTLP
batch processor runs on its **own thread outside the tokio runtime** — the async
reqwest client panics there with "no reactor running", on a background thread,
so the process keeps serving and the collector silently receives nothing.

## Background jobs run on every instance

`crates/rv2-jobs` is periodic in-process work, **not a queue**. Every instance
runs every job, nothing survives a restart, and a failure is not retried — it
just runs again next period. Do not register a job whose second concurrent
execution would be a defect. Read that crate's module docs before adding one.

## The gate does not render a page

`cargo xtask live` drives the API with reqwest and JSON. `cargo xtask collection`
(run by hand, not part of `ci`) drives the public A2UI collection in Chrome.
The dashboard needs manual browser checks. The login screen once shipped as a
native HTML form POST
that could not submit anything — no state on the fields, no `name` attributes,
form-encoded against a JSON-only route — while every test stayed green and the
whole dashboard was unreachable behind a working redirect to `/login`.

So: **if you change a view, open it.** `dx serve --package app --platform web`
and click the thing. The suite will not tell you.

## Things deliberately not built

- **A bundled AI model or remote model provider.** `rv2-ai` supplies grounded
  request, review, and validation contracts only. Product crates choose a
  runtime when one serves a real customer gate; local-only is default and
  deterministic core value must remain available.
- **A durable job queue.** The seam is a leased queue over AllSource
  (`job.claimed` / `job.finished` events); it needs a real workload first.
- **Product-specific discovery credentials.** SSG, release staging, sitemap,
  IndexNow, and static Fly serving are built. Search Console verification files,
  canonical domains, and product identity belong in each product repository.

Do not quietly fill one of these in as a side effect of another change.
