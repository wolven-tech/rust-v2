# Changelog

Notable changes to this workspace. Format loosely follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Nothing here is released yet — the workspace is at `0.1.0` and every crate is
`publish = false`.

## [Unreleased]

### Changed — cost and latency (2026-12-26)

- **`dependency_health` runs only when `METRICS_ADDR` is set.** Without a
  recorder its gauges went nowhere, and it still called Core every 30 s
  (2,880 calls a day per instance) through Flycast, which wakes a suspended
  Core. Other jobs still register either way.
- **The posts worker flushes its read model every 60 s, not every 5 s.** SDK
  0.31.1 flushes on a timer whether or not anything changed, and each flush
  upserts every live post and tombstone, so an idle instance wrote the whole
  read model 17,280 times a day.
- **`PATCH /users/{id}` folds its response locally** from the state it just
  read plus the event it appended (`rv2_allsource::fold_appended`): one Core
  call fewer per edit. `PATCH /posts/{id}` keeps its read-back, because
  `GET /posts` is served by the posts worker and the read-back's delay narrows
  the window in which a list straight after an edit shows the old title.
- **`/ready` checks Core at most once per 5 s** (`ReadyCache`), single-flight,
  and logs "not ready" once per check rather than once per hit. The projection
  state stays live.
- **The default log filter is `info`**, not `info,api=debug`. No deploy sets
  `RUST_LOG`, so production logged one line per rate-limited request. With
  metrics also off, a 429 now leaves no trace in a stock deploy.
- **CORS preflights are cached for 600 s.** Every JSON POST from the SPA was
  preceded by an `OPTIONS` round-trip after the browser's 5 s default.

### Fixed — cleanup round 2 (2026-12-19)

From [`docs/reports/2026-12-19-cleanup-round-2.md`](docs/reports/2026-12-19-cleanup-round-2.md):
129 findings from a read-only audit of `354f418`, with the owner's decisions
recorded in the report.

- **Gates check their tools' exit status.** The wasm boundary step read
  `cargo tree` output without checking it, so a failing `cargo tree` printed
  nothing and the boundary "held"; it and three gates sharing the pattern now
  fail when the tool fails.
- **xtask reaps its children on a signal.** SIGTERM, SIGINT and SIGHUP reached
  only `supervise()`; children started through `.output()`/`.status()` outside
  it, and the Core started by `cargo xtask core`, outlived an interrupted xtask.
- **Staging scans bytes with `memmem`.** `stage_app`, `bundle_contains` and
  `extension_contains` still searched the 14 MB wasm with `windows().any()`.
- **The dashboard pages its posts.** `rv2_client::list_posts` takes a
  `ListPostsQuery`; it sent none and stopped at the server's default 50.
- **Neutral starter identity.** The footer's Legal column linked `/privacy`
  and `/terms`, which do not exist, and is gone; `cargo xtask collection` uses
  a placeholder identity instead of Rendergate's. A `NotFound` route renders
  inside `Shell` with `noindex` and is staged as `404.html` for both release
  profiles, and staging fails on an internal link that resolves to no staged
  route or asset.
- **Docs describe the tree.** `SECURITY.md` no longer points at the deleted
  vendored crate or calls Google sign-in unwired; README's known gaps, ADR 001's
  D3/D5/D16/D20 rows, R3 and client sample, and the decision count (20,
  `D1`–`D20`) match the code.

### Removed — cleanup round 2 (2026-12-19)

- `rv2-ui` operands no consumer ever used (`BadgeFill::Takeable`/`Strong`/`Quiet`,
  `Width::Wide`, `Space::Tight`, `Dated::Published`, `ReasonStyle::Evidence`,
  `Foil::Linear`/`Rainbow`) and their ADR 003 rows.
- Unused `Serialize`/`Deserialize` halves on contract DTOs, and `register`'s
  always-`None` `full_name` parameter.
- `.cargo/audit.toml`, `meta.toml`'s `audit` task and the standalone
  `cargo xtask kit-colours`/`kit-prefixes` commands; `cargo deny` is the
  advisory check and `cargo xtask ci` runs both scans.
- The unread `AllSource.query` field; the empty-URL check moved to config.

### Changed — cleanup round 2 (2026-12-19)

- `rv2-kit` uses `rv2-affect`'s DOM helpers through a `#[doc(hidden)] pub mod dom`
  instead of five copies.
- `Coordination::Local` and `build_state_with` are behind the `test-faults`
  feature; folds call `DomainEvent::occurred_at()`.
- `gallery_now()` collapses to `NOW_MS`.

### Added — strict-CSP kit hosts (#67, 2026-12-18)

- **Eval-free ports.** The kanban board, automation canvas and flow editor,
  agent task board and single run status card run with zero `document::eval`,
  so a host with `script-src 'self' 'wasm-unsafe-eval'` can mount them; 18
  kit-eval ratchet entries removed.
- **`cargo xtask kit-reach`** follows reach across `rv2-kit` and `rv2-affect`
  and prints each file's evals, raw HTML, URL sinks, style variables and
  sheets; `--islands` adds a host's own sources. `kit-eval` counts with the
  same `syn` scanner.
- **`read_only` mode** on those five components: no action controls, no local
  data writes, only open and select reported (`on_open`, `on_select`).
  `AgentRoster`'s `cost_this_week` is `Option<f64>`.

### Changed — stack (#66, 2026-12-17)

- **AllSource SDK 0.31.1, Core 0.31.2.** The posts projection worker runs again
  on read-model hydrate, and `cargo xtask live` refuses a Core of any other
  version instead of failing contract tests with misleading assertions.
- **`better-auth-allsource` from crates.io (0.15.4)**; the vendored copy and
  its bridge are deleted.
- **Rust 1.100.1**, MSRV 1.89 derived from the dependency graph, and
  `[workspace.lints]` with `unsafe_code = "deny"`.

### Changed — every check runs locally (2026-12-16)

- **No GitHub Actions workflow.** `ci`, `collection`, `deps`, `live` and
  `vendor-check` are deleted; what they checked runs in `cargo xtask`. Supply
  chain (`cargo deny`, one lockfile) moved into `cargo xtask ci lint`;
  `vendor-check` went with the vendored bridge it watched, replaced by
  crates.io `better-auth-allsource` 0.15.4; the A2UI Chrome run is `cargo xtask collection`, and
  `cargo xtask live` was already the live-Core job. `cargo xtask ci lint` fails if
  a workflow file appears that the closed, empty `ALLOWED` list in
  `tooling/xtask/src/actions.rs` does not name.
- **Branch protection requires no status check**, since none is reported any
  more; Dependabot no longer watches GitHub Actions.
- **xtask owns its children.** Each step runs in its own process group under a
  285-second deadline (`XTASK_STEP_TIMEOUT` lowers it); a step past it, or an
  xtask that is interrupted, is killed with every process it started. An outer
  `timeout` used to kill xtask and leave its `cargo` holding the build lock.
- **New lint steps:** `cargo machete` over every member (`vendor/` keeps its
  upstream manifest), and a check that every workspace member and `[patch]`
  path reaches the Docker build context.
- **The Dockerfile copies the allowlisted context.** Its hand-kept manifest
  list had fallen seven members and the vendored patch behind, so the image no
  longer resolved; `.dockerignore` is now an allowlist.
- **The predecessor scan reads tracked files only** (`git grep`), so a local
  graph export or log can no longer fail it.
- `docs/README.md` indexes every document. `cargo-sort.toml` (run by nothing) is
  deleted; `meta.toml` drops its per-crate library projects and `bacon`'s wasm
  job runs `cargo xtask wasm`, so neither keeps a crate list of its own.
  `.claude/skills/prove-it` links to the prove-it skill for Claude Code.

### Removed — dead code from the stack cleanup audit (2026-12-16)

[`docs/reports/2026-12-16-stack-cleanup-audit.md`](docs/reports/2026-12-16-stack-cleanup-audit.md)
records each finding and the owner's decision.

- **`crates/rv2-email`** with `resend-rs` and `tera`: `AppState.mailer` was read
  nowhere. It returns with its first sender, verification mail for Google
  sign-in. Dead server and contract surface went with it.
- **Parked `rv2-ui` items with no consumer**, and the web router split into
  modules.
- `rv2-kit`'s dev profile drops line tables.

### Added — Cloudflare, kit and A2UI (2026-11-20 to 2026-12-08)

- **Cloudflare static release profile**: `cargo xtask stage-cloudflare`,
  `prepare-cloudflare` and `receipt-cloudflare`.
- **Google sign-in** on `apps/api` with a signed pending-origin return target
  ([design](docs/plans/2026-11-26-google-sign-in-design.md)).
- **A2UI surfaces** rendered from the rv2 catalog; catalog v1 frozen at
  `crates/rv2-a2ui/catalog/released/v1.json`; `rv2-isa` learned what an agent
  may place; the public collection previews every catalog component
  ([report](docs/reports/2026-12-05-a2ui-collection.md)).
- **`rv2-affect` and `rv2-kit`**: the affectUI port and the clean-room rebuild
  of the Pro items, brought to high parity, browsable on the site, with bet page
  templates, an ad consent gate, an icon rail, a details column and `StepRail`.
- **`rv2-ui` additions**: tactile, readout, overlay and catalogue components,
  and a shared dismissible consent footer.
- **`main`'s branch protection** versioned as data with `cargo xtask protection`.

### Fixed (2026-11-20 to 2026-12-07)

- Auth, tenant-read, post-list and gate defects from the whole-repository
  review ([003](docs/review/003-whole-repo-review.md)).
- The kit reaches the DOM through `web-sys`, so it runs without `eval`.
- Kit dark theme and 390px amendments; cold kit builds split into bounded
  phases.
- Dependency updates through Dependabot (posthog-rs, syn 3, base64, gloo-net
  and routine groups); dependency debug info dropped from dev builds.

### Removed — the hiring register and beads

- **`apps/hiring`, `crates/rv2-hiring` and `tooling/hiring-register`.** The
  register deploys from `uk-tech-hiring-dashboard`, not from here, so this
  foundation was carrying a product it does not ship: three crates on every
  build, test and wasm32 boundary check. Its docs went with it — the Ledger
  dark theme, the role-hunt report and the handover plan.
- **The beads issue tracker** (`.beads/` and its `.gitignore` lines). It held one
  epic, now closed; the decisions it tracked are in
  `docs/architecture/003-ui-semantic-isa.md` and this changelog.

### Changed — `rv2-ui` is a semantic instruction set

[`docs/architecture/003-ui-semantic-isa.md`](docs/architecture/003-ui-semantic-isa.md)
fixes the kit's vocabulary as registers (tokens), operands (enums) and
instructions (components), and `cargo xtask ci` now fails an app that writes a
raw control, heading or link instead of using one.

- **One theme.** `crates/rv2-ui/assets/theme.css` holds every register and the
  registry aliases. `apps/app` and `apps/web` import it instead of carrying
  byte-identical copies; a product theme overrides values only.
- **Hooks default to registers.** `--rv2-shell-*` and `--rv2-command-*` resolve
  to the theme (with their old hex as fallback), so the header and the command
  picker take the page's focus colour instead of two blues of their own, and
  `CommandSelect` is no longer a cream box on a dark theme. New
  `--rv2-shell-done` / `--rv2-shell-done-ink` replace two hard-coded greens.
- **New operands:** `Variant::Outline`, `Variant::Link`, `Size::Small`,
  `Tone::OnInk`, `Width::Narrow`, `Width::Dense`, `HeadingSize::Title`,
  `BadgeFill`, and `Pad` for `Card`. `Display`, `Section` and `Title` headings
  use `--font-display`, which defaults to the body family.
- **New instructions:** `Input` (which `TextField` now wraps), `TextLink` with
  `TEXT_LINK` / `TEXT_LINK_STRONG` for router links, and `LinkButton` gains
  `download` and a `disabled` that removes the `href` rather than only blocking
  the mouse.
- **Composites use atoms.** `Hero`, `FeatureCard`, `StepList`, `PricingCard` and
  `Footer` are built from `Eyebrow`, `Heading`, `Text`, `Card` and `Container`.
- **`Card` is flat**, without `shadow-sm`, matching every hand-made surface it
  replaced.
- **Breaking:** `NavItem`, `ProductNavItem` and `ProductHeaderAction` are one
  `NavLink` (`NavLink::route(key, label, href)` for a route,
  `NavLink::new(label, href)` otherwise, `.external()` for either). `Row`,
  `Stack` and `TabsVariant` are removed; nothing used them. A product that
  copied the kit keeps its copy until it pulls this.
- **Apps migrated.** `apps/web` and `apps/app` use the kit's instructions
  throughout. Two `/motion` inputs that had lost their focus ring have it back.

### Fixed — the predecessor-stack check could fail unactionably

- It now skips binary files. Its only remedy is a `predecessor-mention-ok`
  marker on the offending line, and a binary file has no line to mark, so a
  match there left no way forward but deleting the file or deleting the check.
  It fired on a task tracker's compressed event store, which had recorded a task
  describing this very grep.


### Changed — AllSource SDK 0.23.0 → 0.24.0

- A **breaking** bump: `IngestEventInput` gained `expected_version`, which broke
  the two places that built it as a struct literal. Both now use
  `IngestEventInput::new(..)` plus `with_*` builders, which is what the SDK's own
  docs ask for and what would have survived the change untouched.
- **Verified against a real Core 0.23.0**, because `allsource-core` has not
  shipped 0.24 — the SDK and the server are on different versions by necessity.
  `cargo xtask live` passes: 13 contract assertions and 3 vertical-slice tests.
  Skew is proven, not assumed.
- **`expected_version` is deliberately not adopted yet.** It is a
  compare-and-swap guard that would close two real races in `apps/api` —
  `create` asserting version `0`, and the read-authorize-append window in
  `update`/`delete` that today resolves as a silent last-write-wins. Wiring it
  needs a version threaded out of the fold, a retry policy, and a `409` arm on
  `ApiError`. Recorded as a `SEAM` in `rv2-allsource/src/writer.rs`.
- Re-checked at 0.24.0 and **still true**: `QueryEventsParams` has no
  `tenant_id`, so `tenant_query` is not deletable; and `CoreClient::ingest_event`
  still normalizes event types unconditionally, so the fixed-point check in
  `EventWriter::append` still earns its place.

### Added — observability and jobs

- **Prometheus metrics**, opt-in via `METRICS_ADDR`, served from a listener of
  their own rather than the application router. `http_requests_total` and
  `http_request_duration_seconds` are labelled by the **matched route**, never
  the request path — labelling by path is one never-expiring time series per
  entity id. Plus `job_runs_total`, `job_duration_seconds`,
  `allsource_reachable` and `projection_caught_up`.
- **OTLP trace export**, opt-in via the specification's own
  `OTEL_EXPORTER_OTLP_ENDPOINT`. Verified against a live collector, which
  surfaced two defects that would otherwise have shipped as "configured, exports
  nothing": the request span was created at `DEBUG` and dropped by the default
  `info` filter, and the async HTTP client panicked with "no reactor running" on
  the SDK's dedicated batch-processor thread. Now `INFO` spans and the blocking
  client.
- **`crates/rv2-jobs`** — an in-process periodic scheduler. A panicking run does
  not kill the schedule, a slow run does not pile up (missed ticks are skipped),
  jobs do not all fire together after a deploy, and shutdown awaits in-flight
  runs. It is **not** a durable queue: every instance runs every job. One job is
  registered, `dependency_health` (only when `METRICS_ADDR` is set).
- `LOG_FORMAT`, `METRICS_ADDR` and `OTEL_EXPORTER_OTLP_ENDPOINT` documented in
  `.env.example`.

### Changed

- `tower_http`'s failure logging dropped from `ERROR` to `WARN`. `/ready`
  answers 503 by design while a dependency is down, and an orchestrator polls it
  on a timer — a page-worthy severity emitted every few seconds, for a condition
  the handler already logs with its own fields.
- `LICENSE` names Wolven Tech Advisory, the entity in rust-v1's own licence.
- `CODEOWNERS` names an individual rather than `@wolven-tech/maintainers`, which
  does not exist — GitHub silently ignores an entry naming a team that has no
  access, so the file looked correct and enforced nothing.

### Fixed — browser sign-in was impossible

- **The login screen was a native HTML form POST** aimed at better-auth's
  JSON-only route: form-encoded against a route that answers JSON-or-400, with
  `value: String::new()` hardcoded, no-op `oninput` handlers, and no `name`
  attributes on the inputs, so the body would have been empty regardless. It
  navigated the browser off the SPA to the API origin and got a `400`.

  Because `/posts` correctly redirects to `/login`, the entire dashboard was
  unreachable in a browser — there was no way back out. The API was never at
  fault, and `cargo xtask live` passed throughout, because it drives the API
  with reqwest and JSON and never renders a page.

  Now: `rv2_client::sign_in` posts JSON with credentials, and the view holds
  signals, prevents the default submit, shows the failure, and navigates on
  success.
- `rv2_ui::TextField` gained `name`, `autocomplete` and `required`. Without
  `name` a field contributes nothing to a form submission and no password
  manager can fill it.
- `rv2_client::sign_out` checked no status, so a sign-out the server refused
  looked exactly like one that worked — the user stayed signed in while the UI
  said otherwise. It and `delete_post` now share one `discard_body` helper.

### Fixed

- **Analytics no longer blocks the request path.** `Analytics::track` called
  PostHog's `capture_immediate`, which sends inline and retries per the client's
  retry configuration; awaited from a handler, that put the vendor's latency and
  full retry budget on every publish — under a comment claiming it never blocked
  on a vendor. `track` is now synchronous and fire-and-forget, so the mistake
  cannot recur without changing its signature.
- **Queued analytics events are now flushed on shutdown.** Fire-and-forget
  capture means events live in an in-process queue; the process exited without
  draining it, losing them silently on every deploy.
- **`/health` no longer calls AllSource Core.** It was one unauthenticated,
  unrate-limited request in and one request out — an amplification path onto
  Core — and logged a line per failure, so a Core outage produced a log flood
  from the probe path.
- **The rate limiter no longer trusts `x-forwarded-for` by default.** Keying on
  the leftmost entry let any caller mint a fresh bucket per request with a fake
  ip, which both bypassed the limit and grew the in-memory key set without
  bound. `TRUSTED_PROXY_HOPS` now selects the hop, and the default of `0`
  ignores the header entirely.
- **`GET /posts` is paginated.** It returned every post, with a response size
  that grew with the store and no signal until it was already a problem.
- **The `GET /posts` fallback scan reports truncation.** Its 10,000-event
  ceiling was silent, and a truncated scan produces folds that are *wrong*
  rather than merely short. Crossing it now logs at `error`.
- **The stylesheet freshness check no longer writes to the working tree.** It
  compiled over the committed files and restored them on mismatch, so an
  interruption left generated CSS staged over the committed CSS.
- **The WASM boundary check runs `cargo tree` twice instead of ten times.** The
  tree depends only on the app, but the loop was nested per server crate.

### Added

- `Dockerfile` and `.dockerignore` — the repository had no container build, so
  it went from `git clone` to `localhost` and stopped.
- `LICENSE` (MIT). `Cargo.toml` declared the licence; the file was absent, which
  on a public repository means all rights reserved.
- `GET /ready` — readiness, reporting Core reachability and whether the
  `posts_v1` projection has caught up, `503` when it should not receive traffic.
  Liveness and readiness answer different questions and now have different
  endpoints.
- `LOG_FORMAT=json` — structured logs, so the fields already attached to spans
  reach an aggregator as fields.
- `TRUSTED_PROXY_HOPS` configuration.
- `AGENTS.md`, `CONTRIBUTING.md`, `SECURITY.md`, `CODEOWNERS`, a pull request
  template, `.editorconfig`, and Dependabot.
- An opt-out marker (`predecessor-mention-ok`) for the predecessor-stack grep,
  so a document can discuss what this replaced without failing CI.

## [0.1.0] — foundation

The initial all-Rust workspace on AllSource: event schemas with golden fixtures,
the domain and DTO layers, the Dioxus component kit, the AllSource integration
with a live contract suite, better-auth over AllSource, and `cargo xtask ci` as
the single gate.
