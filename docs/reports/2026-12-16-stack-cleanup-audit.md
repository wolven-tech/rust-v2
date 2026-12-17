# Stack cleanup audit — 2026-12-16

A read-only audit of the workspace for dead code, refactors and stack
modernisation, run as six finders (UI dead code, server dead code, contract
crates, repo hygiene, refactors, modernisation), each followed by an
adversarial verifier that re-ran the searches and tried to refute every
finding. 69 findings, 2 refuted, 67 kept: 44 confirmed, 23 needing an owner
decision. The decisions taken are recorded below; the work lands on the
`chore/stack-cleanup` PR.

## Scope and limits

- Searches were text searches (`grep`, `cargo metadata`, `cargo tree`,
  `cargo machete`) and crates.io lookups. No build, test or browser run was
  part of the audit; each lane's change is gated by `cargo xtask ci` on the
  combined tree.
- "Unused" means no reference outside the item's definition and its own unit
  tests. References from the `/kit` or `/components` galleries are reported as
  gallery-only, not as unused.
- Event variants, fold arms, golden payloads and the frozen A2UI catalog were
  excluded by rule (AGENTS.md, items 3 and the A2UI paragraph).

## The hiring residue

The hiring app and its crates were removed in `860b5c2`. What remained is the
set of `rv2-ui` components only hiring rendered, parked in
`docs/architecture/003-ui-semantic-isa.md` under "Not decided here". Five of
them have since gained consumers (`Badge`/`BadgeFill`, `Select`, `Pad::None`,
`TextLink`, `Swatch`); the rest have none. The remaining `"Hiring"` strings in
`rv2-kit` tests and `rv2-gallery` are demo fixture text.

## Decisions (owner, 2026-12-16)

| Question | Decision |
|---|---|
| Parked `rv2-ui` items with no consumer | Delete `Disclosure`, `Status`/`StatusTone`, `FieldSet`, `Tabs`/`Tab`, `Width::Dense`, `Variant::Link`, `TextLink` `strong` + `TEXT_LINK_STRONG`, `Bar`. Keep `Checkbox`: it is the ISA's only replacement for a raw checkbox. |
| `rv2-email` (wired, never sent) | Remove the crate, `resend-rs`, `tera` and its env lines; re-add with email verification. |
| `rv2-client` `update_post`, `delete_post`, `get_user`, `update_profile` | Remove; the API routes stay. |
| `rv2-ai` (no dependents) | Keep as the ADR 002 contract seed; fix the wording that implies a consumer. |
| Posts projection worker (hard-coded `None`) | Exercise it against Core 0.31 during the SDK bump; delete it if it does not work there. |
| `KitGallery`/`AffectGallery` examples | Drop; `/library` renders the registry. |
| `apps/app/examples/longhand_gallery` | Delete: product code in the starter. |
| `rv2-kit`/`rv2-affect` consumer | Name the `/components` library as their consumer in 003 (UI8). |
| `rv2-ui` vs `rv2-affect` parallel types | Keep AF2's split; fix the stale text only. |
| GitHub Actions workflows | Port what they check into `cargo xtask`, delete the workflows (standing rule: checks run locally). |
| Minor | Delete `cargo-sort.toml`; add `cargo machete` to xtask with `vendor/` ignored; `[workspace.lints]` with `unsafe_code = "deny"`; MSRV derived from dependencies; expose the prove-it skill via a `.claude/skills` symlink; delete the stale `.worktrees/a2ui-receipts-e3edc8b`. |

## Lanes

Each lane is one Claude Code session in its own worktree, owning a disjoint
file set; the orchestrator integrates their commits onto the PR branch.

| Lane | Wave | Owns | Findings |
|---|---|---|---|
| A server | 1 | `apps/api`, `crates/rv2-allsource`, `rv2-shared`, `rv2-events/src`, `rv2-domain`, `rv2-client`, `rv2-email` (delete), `better-auth-allsource`, root `Cargo.toml`, `.env.example` | srv-01, srv-03, srv-05..10, H3, contract-02..06 |
| B ui/docs/web | 1 | `crates/rv2-ui/src`, `crates/rv2-ai` (docs), `apps/web/src`, 003, 005, `docs/design-system/kit-index.*`, both `tailwind.css` | ui-parked-*, ui-bar, ui-scope-doc, R9, R11 text, contract-01 text |
| C kit refactor | 1 | `crates/rv2-kit`, `rv2-affect`, `rv2-gallery`, `crates/rv2-ui/tests`, `apps/app/examples` | R1..R8, R10, affect-colorpickerpanel-dead |
| D hygiene/tooling | 2 | Dockerfile, ignores, `meta.toml`, `bacon.toml`, AGENTS/README/CHANGELOG/CONTRIBUTING, `docs/README.md`, `tooling/xtask`, `.github` | H1..H15, H18, H20, srv-02, srv-11 |
| E AllSource 0.31 | 3 | `rv2-allsource`, `apps/api/src/infrastructure`, `docker-compose.yml`, lockfile | mod-allsource-sdk, H17, lock refresh, srv-04 |
| F toolchain | 4 | `rust-toolchain.toml`, `.clippy.toml`, `[workspace.lints]`, lint fixes | H16, mod-rust-toolchain, hyg-workspace-lints |

## Outcome (2026-12-17)

All six lanes landed. Against `c3d76ac`: 769 files changed, 41,967
insertions, 48,442 deletions.

| Check | Result |
|---|---|
| `cargo xtask ci lint` / `build` / `test` / `verify` on rust 1.100.1 | all exit 0 |
| `cargo xtask ci test` | 95 test binaries (was 227), 3,425 passed, 0 failed, 19 ignored |
| `cargo xtask live` against a native AllSource Core 0.31.2 | 14 `core_contract` (B15/B16 read model, B18 now `[1,2,3]`) and 4 `vertical_slice` tests pass; run by lane E, not repeated on the final head |
| Browser, `dx serve --ssg` | `/`, `/kit`, `/a2ui`, `/motion`, `/about`, `/components` and all 283 `/components/<slug>` pages return 200 and render |

Where the outcome differs from the plan:

- **Posts projection worker re-enabled, not deleted.** Core 0.31 serves the
  read-model routes the worker needs, so it hydrates from read-model paging
  (`posts_v3`) and `GET /posts` uses it only once caught up.
- **better-auth-allsource now comes from crates.io (0.15.4)**, and the
  vendored crate is deleted. The swap opts into a tenant and backfills
  `emailNormalized` at startup. A pre-0.15 mixed-case user was rejected
  before the backfill and accepted afterwards.
- **`rv2-kit` builds without line tables in dev.** With them its build ran
  past the 5-minute gate cap; without them it took 1m52s.

Gate defects found and fixed along the way:

- `timeout … cargo xtask ci <phase>` killed `xtask` but not its child
  `cargo`, which kept running and kept the build directory locked. `xtask` now
  runs each child in its own process group and kills the group on its deadline.
- Under `cargo run`, `CARGO_PKG_NAME` makes cargo-machete 0.9 read its own
  arguments as paths. The machete step now clears that variable.

## Follow-up checks (2026-12-18)

`cargo xtask collection`, `cargo xtask live` and a dashboard walk-through ran
on this branch with PR #67 stacked on it. #67 changes no server crate,
profile or release step, so these results cover this branch's changes too.

| Check | Result |
|---|---|
| `cargo xtask collection` | 289 routes staged; Chrome checks pass at 320, 390 and 1280 px in both themes |
| `cargo xtask live` against Core 0.31.2 | 14 `core_contract` and 4 `vertical_slice` tests pass |
| Dashboard (`dx serve --package app`) | sign-in, post create and open, Runway calculation, sign-out, and redirect to `/login` afterwards |

Defects the collection and live runs found, all fixed on this branch:

- **Release wasm failed to bind.** On rust 1.100 `strip = true` drops every
  wasm custom section, wasm-bindgen's included, so `dx build --release` for
  the web platform failed. `[profile.wasm-release]` now strips debug info
  only; the shipped wasm still has no custom sections, because dx's wasm-opt
  pass removes them after bindgen.
- **SSG silently dropped pages.** `dx build --ssg` requests every route at
  once, macOS caps a listen backlog at 128, and 136 of 289 requests were
  reset while dx reported success. Staging now renders each missing route
  against the built server, one at a time, and fails on any page still missing
  or linking assets by source path.
- **Staging ran past five minutes.** The asset prune searched every page and
  the 14 MB wasm with a naive byte scan in an unoptimised xtask; it uses
  `memchr::memmem` now.
- **`cargo xtask live` accepted any Core.** An older Core (0.23) on :3900
  failed B15/B16/B18 with assertions that read as code defects. `live` now
  refuses a Core whose `/health` version is not the pinned 0.31.2.

Not checked: a Docker image build (no cached builder; a cold release build
does not fit the 5-minute limit), and the runtime image move from bookworm to
trixie (left on bookworm).

## Findings

Verdicts are the verifier's. `needs-decision` items are resolved by the table
above.

| id | kind | verdict | confidence | finding | action |
|---|---|---|---|---|---|
| `ui-parked-now-used` | hygiene | confirmed | rock | Parked 'hiring-only' list in 003 is stale: Badge/BadgeFill, Select, Pad::None, TextLink, Swatch have consumers | Edit 003:249-254 to drop Badge/BadgeFill, Select, Pad::None (catalog-frozen), TextLink (keep TEXT_LINK_STRONG/strong prop listed), Swatch. Adjust lib.rs:38-41 wording. Swatch -> pub(crate) optional; would drop it from lib.rs:133 re-export and regenerate kit-index.md + kit-index.json (rv2_isa::index::check xtask main.rs:185). |
| `ui-parked-zero-consumers` | dead-code | needs-decision | rock | Delete truly unused parked rv2-ui items: Disclosure, Status/StatusTone, FieldSet, Tabs/Tab (tabs.rs), Width::Dense, Variant::Link, TextLink strong + TEXT_LINK_STRONG | Owner decides per 003 'Not decided here'. If delete: one commit removing items + tabs.rs + mod decl, Variant::Link arm and Size::classes special case (primitives.rs:52-55) + its inline tests, strong prop + TEXT_LINK_STRONG, re-exports lib.rs:117,132-134,149, form.rs:275 doc link, 003 rows 88,89,129,131,138,140,210,219,250-252; regenerate kit-index.md AND kit-index.json; `cargo xtask styles` for both tailwind.css. |
| `ui-checkbox-test-only` | dead-code | needs-decision | sand | Checkbox has no app consumer; only test + ISA replacement table | Batch with parked-list decision. If deleted: remove isa.rs:52 'Checkbox' entry, field_contracts.rs:4,153 case, 003:129,251, regen kit-index md+json. |
| `ui-bar-gallery-only` | dead-code | needs-decision | sand | Bar is gallery-only (/kit) with no named external consumer | Owner names consumer in 003 or delete Bar + /kit demo + catalogue.rs cases + 3 doc links + 003:100 ('Bar,' only, Arrive stays for SplitBar), 138, 250; regen kit-index md+json and tailwind. |
| `ui-scope-doc-incomplete` | hygiene | confirmed | rock | rv2-ui lib.rs Scope names 4 exceptions but ~70 exports are /kit-gallery-only; consumers named elsewhere | Rewrite lib.rs Scope to defer to 003 named-consumer column + NEXT_BET_START (templates, affiliate, ad_gate) + design-system/consent-footer.md; state /kit gallery does not count as a consumer. Then exports absent from all = UI8 list. |
| `affect-colorpickerpanel-dead` | dead-code | confirmed | rock | rv2-affect ColorPickerPanel has zero references | Delete ColorPickerPanel + doc sentence color_picker.rs:2, or add demo in rv2-gallery/src/affect/inputs.rs if port parity wanted. Check any helper used only by Panel. |
| `kit-pub-internal-parts` | refactor | refuted | sand | rv2-kit/rv2-affect sub-components pub but only used inside their own screen | Drop. Optional: MenuLevel/WizardChips/Settings* -> pub(crate) after grep of tests/ per item; not worth a lane. |
| `kit-affect-gallery-only-crates` | dead-code | needs-decision | water | rv2-kit (~192k lines) and rv2-affect (~31k) have no product consumer, gallery-only | Owner decides: /components public library as named consumer (record in 003/UI8) vs split crates to own repo. No deletion. |
| `css-no-dead-classes` | hygiene | confirmed | rock | No orphan CSS classes found in hand-written stylesheets | None. Regen tailwind.css after any rv2-ui deletion. |
| `ui-inline-test-modules` | hygiene | confirmed | sand | Inline #[cfg(test)] mod tests in rv2-ui sources | Only when Variant::Link deleted (decision-gated): drop Link cases; move remaining pub-API cases to crates/rv2-ui/tests/ if touching file anyway. Otherwise leave. |
| `srv-01` | refactor | confirmed | sand | Vendored better-auth-allsource bridge exit condition met: upstream 0.15.x requires better-auth-core ^0.10 | Swap to better-auth-allsource = { version = "0.15", default-features = false, features = ["rustls"] }. At apps/api/src/infrastructure/auth/better.rs:78 chain .with_tenant_id(env ALLSOURCE_TENANT_ID or "default"), which is mandatory. Run cargo xtask live auth tests against existing event data to confirm upstream reads the legacy ids and email shape and decide whether backfill_normalized_emails is needed. Then delete crates/better-auth-allsource, drop the workspace member, Dockerfile:38 COPY line, vendor-check.yml, and the PROVENANCE refs in docs. Do not claim reqwest 0.12 leaves the graph. |
| `srv-02` | hygiene | confirmed | rock | vendor/better-auth [patch.crates-io] still required; machete flags are inert; stray untracked vendor Cargo.lock | Keep the patch. Delete untracked vendor/better-auth/Cargo.lock and add 'vendor/*/Cargo.lock' to .gitignore. Add a [package.metadata.cargo-machete] ignored list only if machete gets wired into xtask ci; otherwise skip it. |
| `srv-03` | dead-code | needs-decision | rock | rv2-email wired but never sent: AppState.mailer read nowhere; crate pulls resend-rs + tera only for itself | Owner picks one. (a) Build design item 14: a better-auth EmailProvider on rv2-email plus the mounted email_verification plugin. (b) Remove the crate. Removal also touches tooling/xtask/src/main.rs:410 (server-only list), Dockerfile:44, apps/api/Cargo.toml:48, Cargo.toml:16,93,103,203, AGENTS.md:50,60, CONTRIBUTING.md:53, docs/architecture/001, .env.example:99-100, and design item 14 text. |
| `srv-04` | dead-code | needs-decision | sand | Posts projection worker never started: AppState.posts hard-coded None, worker module + 3 branches unreachable at runtime | Run cargo xtask live B18 on the current Core. If it passes, re-enable the worker in build_state. If it fails, the owner decides between parking (record in 001 C.2-f, keep) and deleting workers.rs, AppState.posts, posts_handle, the 3 branches, the folders.rs:47 pub(crate) seed note, and the B18 contract test plus ledger row. |
| `srv-05` | dead-code | confirmed | rock | Unused pub items in rv2-shared::auth | Delete AuthUser::is_admin. Delete render_set and its tests at auth.rs:132-140, or move it under cfg(test); re-add when a role write path lands. |
| `srv-06` | dead-code | confirmed | rock | rv2-allsource over-wide pub surface: unused re-export and accessor | Drop the QueryEventsParams re-export and TenantReader::tenant. Narrow TenantReader, envelope_from_sdk and apply_post_event to pub(crate). Keep append_with_metadata pub if tests/core_contract.rs b2 calls it, because an integration test is external. Leave the vendored DEFAULT_TENANT duplicate to srv-01. |
| `srv-07` | hygiene | confirmed | rock | Unused [workspace.dependencies] entries in root Cargo.toml | Delete the allframe-core, axum-extra and tower entries. Delete the better-auth-core entry (moot after srv-01). Delete the rv2-ai workspace.dependencies entry only; keep the crate as a member, since it is a contract seam checked by the xtask wasm list. |
| `srv-08` | hygiene | confirmed | rock | .env.example missing ALLSOURCE_TENANT_ID read by two crates | Add '# ALLSOURCE_TENANT_ID=default' with a one-line note to the AllSource section of .env.example. |
| `srv-09` | dead-code | confirmed | rock | Dead cargo feature native-tls on better-auth-allsource (banned by deny.toml) | Moot under srv-01: upstream carries the feature, and it is harmless with features=["rustls"]. If the vendor stays, remove the feature and record the edit in the PROVENANCE local-edits table (rule 2). |
| `srv-10` | refactor | confirmed | sand | Test-only fault injection lives in production AppState | Add an apps/api feature 'test-faults'. Gate the Faults field and its reads behind it, compiling the reads to a const false when off. Enable it via a self dev-dependency or required-features on the google_sign_in test. The xtask test invocation may need the feature. |
| `srv-11` | hygiene | needs-decision | sand | 5 GitHub Actions workflows contradict founder no-Actions rule; vendor-check.yml now obsolete | Delete vendor-check.yml together with srv-01, with no decision needed. Port the rest to xtask (ci, live, a collection Chrome step, deps via cargo-deny locally) plus an actions.rs gate with an empty ALLOWED list. The founder confirms whether any workflow stays. |
| `srv-12` | hygiene | confirmed | rock | No stale allow(dead_code)/allow(unused), no hiring/beads leftovers in server crates | None. |
| `contract-01` | dead-code | needs-decision | rock | rv2-ai crate has zero consumers | Default (a): keep crate per AGENTS.md:139 + NEXT_BET_START.md:61; reword feedback.rs:222 doc to 'a product using rv2-ai maps DataBoundary onto it' and regenerate kit-index.md/json via tooling/isa. (b) park only on owner call: drop member Cargo.toml:11, workspace dep :198, xtask main.rs:381, update AGENTS.md:45,139, README.md:107, NEXT_BET_START.md:61, ADR 002 status. |
| `contract-02` | dead-code | needs-decision | rock | rv2-client update_post/delete_post/get_user/update_profile never called | If removed: also drop now-unused imports UpdatePostRequest, UpdateProfileRequest, UserView at crates/rv2-client/src/lib.rs:30-31; discard_body (:123) stays (used :220,:232,:368). API routes + domain fns stay. If kept: build views in apps/app/src/views.rs end-to-end and open in browser. |
| `contract-03` | hygiene | confirmed | rock | rv2-events wire::test_support is shipped unconditionally; its doc names a feature that does not exist | #[cfg(test)] pub(crate) mod test_support at wire.rs:111; rewrite doc :106-110. lib.rs:262 import still resolves (same crate, cfg(test)). Check imports used only by test_support (chrono DateTime etc.) don't go unused in non-test build. ADR 001 snippet unaffected. |
| `contract-04` | dead-code | confirmed | sand | rv2-events parse_stream and EventEnvelope::ingested_at_utc used only by own unit tests | Remove both fns + their tests (lib.rs tests near :319-327, :367, :387); verify StreamKind/DateTime imports still used. Or keep if owner plans a consumer. sand. |
| `contract-05` | hygiene | confirmed | rock | DomainEvent::USER_WIRE_TYPES has only test callers | No change; symmetric with POST_WIRE_TYPES, partition test needs it. Not a removal candidate. |
| `contract-06` | hygiene | confirmed | rock | rv2-domain pub helpers/consts only used inside crate | Keep Validated pub. Consts/non_empty_bounded: pub(crate), or share limits client-side which requires adding rv2-domain (wasm-safe) dep to apps/app/Cargo.toml and maxlength on inputs at views.rs:191,197. Owner pick. |
| `contract-07` | refactor | confirmed | rock | double_option duplicated in rv2-events and rv2-api-types on purpose | No change. |
| `contract-08` | hygiene | confirmed | rock | rv2-api-types, rv2-a2ui: no dead pub items found | None. |
| `H1` | hygiene | confirmed | rock | Dockerfile manifest-copy list missing 7 workspace members and the vendor patch; image build broken | COPY missing 7 manifests + vendor/better-auth (whole dir, small) before fetch; extend stub loop to tooling/isa (main.rs) and any bin crates. Or cargo-chef recipe. Add xtask check: Dockerfile COPY set == cargo metadata members + patch paths. Verify with one docker build (not run here). |
| `H2` | hygiene | needs-decision | sand | 5 GitHub Actions workflows still tracked despite the owner's no-Actions rule | Owner decides. If yes: port deny/live/vendor-check/collection into xtask, delete workflows, port Rendergate actions.rs ALLOWED gate, drop required 'check' context + decide protection.rs/tests fate, drop github-actions ecosystem from dependabot.yml, update CONTRIBUTING + README badge. |
| `H3` | hygiene | needs-decision | sand | Vendor-bridge exit condition met: upstream better-auth-allsource now requires better-auth-core ^0.10 | Download 0.15.4 crate, diff src/client.rs vs local edits (event-family scan, newest snapshot, tombstones, tenant_id). If carried: delete crates/better-auth-allsource, version dep in workspace, drop member from Cargo.toml + Dockerfile + meta.toml, delete vendor-check.yml, enable rustls via workspace reqwest unification. Else upstream PR, keep bridge, fix PROVENANCE:12,47. |
| `H4` | hygiene | confirmed | rock | CHANGELOG has no entries since 2026-10-21; 40 later commits unrecorded | Backfill [Unreleased] from 41 commits since 860b5c2. Optional xtask check skipped (no clear rule source); keep to backfill. |
| `H5` | hygiene | confirmed | rock | meta.toml projects omit 9 workspace members | Add 9 projects or cut per-crate meta projects and point at xtask. Pair with H6/H7 drift fix (one source list). |
| `H6` | hygiene | confirmed | rock | bacon.toml wasm job lists 7 of 13 crates but claims to be 'Same command CI runs' | bacon wasm job -> `cargo xtask` subcommand (or exposed const list); add --all-features to clippy job. |
| `H7` | hygiene | confirmed | rock | AGENTS.md crate lists drift from the xtask wasm-boundary gate | Sync AGENTS.md lists to main.rs:376-412; README crate table rows for rv2-a2ui, rv2-a2ui-dioxus, rv2-gallery. Coordinate README with Codex worktree. |
| `H8` | hygiene | confirmed | rock | No docs index; 27 docs not linked from README, AGENTS or CONTRIBUTING | Create docs/README.md indexing every folder; link review rounds from parent design docs; link from README docs table + AGENTS. Codex worktree edits docs/DISCOVERY_RELEASE.md and adds docs/reports file -> coordinate. |
| `H9` | hygiene | confirmed | rock | xtask module docs and usage omit the cloudflare subcommands; cargo deny note assumes an Actions job | Add 3 commands to module doc only; reword deny note after H2 decision. Land after/with Codex cloudflare-content worktree. |
| `H10` | hygiene | confirmed | rock | Stale comment: styles.rs says CARGO_MANIFEST_DIR is tooling/tailwind | Change comment to tooling/xtask. Leave 001 as design history. |
| `H11` | dead-code | needs-decision | rock | cargo-sort.toml is not run by any gate | Delete cargo-sort.toml (and 001:49 is design history; leave) or add `cargo sort --check --workspace` to xtask lint. |
| `H12` | hygiene | needs-decision | sand | Untracked vendor/better-auth/Cargo.lock and the unused-dependency check are not guarded | Ignore /vendor/*/Cargo.lock in .gitignore (+ .dockerignore). Owner: strip unused non-optional vendor deps vs keep upstream parity. Add machete step to xtask ignoring vendor. |
| `H13` | hygiene | confirmed | rock | .playwright-mcp/ untracked and not ignored; other local dirs rely on self-ignores or the global gitignore | Add /.playwright-mcp/, /graphify-out/, /.gstack/, /.worktrees/, /.chronis/, /proofshot-artifacts/ to .gitignore. |
| `H14` | hygiene | needs-decision | rock | .worktrees/a2ui-receipts-e3edc8b is not a git worktree; it holds 3 stale check receipts | Owner: archive receipts under docs/reports evidence or delete dir. No deletion by agent. |
| `H15` | hygiene | confirmed | rock | no_predecessor gate walks untracked local dirs (38M graphify-out, .local, .worktrees) | Switch to `git grep -I -n -E` (tracked only) keeping xtask pathspec exclusion ':!tooling/xtask'. Note .github exclusion behaviour changes: keep ':!.github' pathspec to preserve. Coordinate with Codex worktree main.rs edits. |
| `H16` | modernise | confirmed | sand | Toolchain and base images behind: Rust 1.97.1 vs stable 1.100.1; Debian bookworm | Separate modernise lane: bump toolchain, xtask ci, trixie images, workspace rust-version. New clippy lints likely -> scope moves. |
| `H17` | modernise | confirmed | water | AllSource pins skewed: SDK 0.24.0, Core 0.23.0 in docs and CI, compose on :latest; crates.io at 0.31.x | Modernise lane: bump SDK+Core together, run cargo xtask live, pin compose tags (both images) to same version. Check tenant_query.rs contract and SDK QueryEventsParams changes; better-auth-allsource upstream uses raw reqwest so unaffected. |
| `H18` | hygiene | needs-decision | rock | prove-it skill lives only in .agents/skills; Claude Code does not discover it | Owner: symlink .claude/skills/prove-it -> ../../.agents/skills/prove-it, or AGENTS.md pointer. |
| `H19` | hygiene | confirmed | rock | Hiring residue is historical only; nothing to remove | None. Optional doc retitle, low value; skip. |
| `H20` | hygiene | confirmed | rock | .dockerignore misses large local dirs that `COPY . .` sends as build context | Allowlist .dockerignore (* then !apps !crates !tooling !vendor !Cargo.toml !Cargo.lock !rust-toolchain.toml) — but check build.rs/include_str! paths reaching docs/ or root files (e.g. styles, catalog JSON) before allowlisting. Do with H1. |
| `R1` | refactor | confirmed | rock | rv2-kit: 134 one-file integration test binaries; collapse into per-group test targets | As proposed: tests/<group>/main.rs mirroring src groups, merge amendmentN_<x>.rs into <group>/<x>.rs. Verify `-- --list` count equal before/after (run once, cores/4). Do with R2 in same change. |
| `R2` | refactor | confirmed | rock | Test helpers render/count/rule_body copy-pasted across 145 test files in 3 crates | New publish=false dev-only crate (or tests/common mod per crate if new workspace member unwanted). Must not be reachable from wasm apps: dev-dependency only. Add to workspace members; check xtask wasm-boundary/machete lists pick it up. |
| `R3` | refactor | confirmed | rock | rv2-kit: 27 eval-based focus helpers bypass internal::focus_id; lowers kit-eval ratchet | getElementById variants -> internal::focus_id; rAF variants -> focus_after_frame (2-frame, check behaviour vs 1-frame); querySelector cases need new internal::focus_selector or stay. Delete local fns incl. series_trend_chart::focus_element (no external ref). Lower kit-eval-ratchet.txt lines. ~46 evals removable. |
| `R4` | refactor | confirmed | rock | rv2-kit: 7 local copies of prefers-reduced-motion media query beside internal::prefers_reduced_motion | Keep internal::prefers_reduced_motion; callers wanting other native default use explicit cfg or `motion_allowed(native_default)`. Replace 7 web_sys copies. Separately eval-based matchMedia strings (7 hits) could also move -> lowers ratchet. Run rv2-kit SSR tests for those 7 components. |
| `R5` | refactor | confirmed | sand | Formatter helpers duplicated per kit module (initials, clock_text, format_tokens, plural, format_count) | As proposed; keep pub fn names as thin re-exports where tests/gallery call module::fn; only merge byte-identical ones; read docs/specs/rv2-kit/<component> first. |
| `R6` | refactor | needs-decision | rock | Standalone KitGallery hand-lists 193 demos parallel to registry::ENTRIES | Owner picks: (a) drop kit_gallery/affect_gallery examples + KitGallery/AffectGallery + section wrappers since /library covers it, or (b) render from registry::ENTRIES by Group. |
| `R7` | refactor | confirmed | rock | rv2-gallery demo files grouped by work-lane/era names, not by kit module | Do after R6. Move demos to kit/<group>/<component>.rs; update registry.rs demo paths. |
| `R8` | refactor | confirmed | sand | Oversized single-component kit files; split model/view per existing dir pattern | First step pure: move geometry fns (1-700) to automation_canvas/model.rs; view split into subcomponents is second, sand. kit-eval-ratchet.txt keyed per file: update paths on move. |
| `R9` | refactor | confirmed | rock | apps/web main.rs mixes router, head, and Kit/Motion/Home/About page bodies | As proposed; verify SSG output via dx serve --ssg, not plain serve. |
| `R10` | refactor | needs-decision | sand | Gallery dark palette CSS duplicated in longhand_gallery example | Owner decides keep/delete longhand_gallery example. If kept, export dark palette const from rv2-gallery and reuse. |
| `R11` | refactor | needs-decision | water | Two component libraries with parallel types: rv2-ui vs rv2-affect | Owner decision on library merge. Independent fix: update AF2 rationale text to name rv2-kit/rv2-gallery as consumers. |
| `R12` | refactor | refuted | water | Two AllSource HTTP clients each re-implement tenant-scoped query | Drop from refactor list; note as upstream constraint only. |
| `mod-allsource-sdk-0.24-routes-removed` | modernise | confirmed | sand | allsource SDK 0.24.0 -> 0.31.1; posts worker hydrate+flush hit projection-state routes Core removed | Bump allsource 0.24.0->0.31.1. Replace workers.rs hydrate (240-258) with read-model enumeration via CoreClient::read_model(POSTS_WORKER_NAME) (0.26 flush target); keep state_flush_entities (now writes read model). Rewrite core_contract.rs b15_b16 (459-466) against read model. No Error::Http audit needed (none matched); keep oauth_routes VersionConflict/Api tests. Update workers.rs:196-222 doc comment (flush/hydrate mechanism text at 213,215). Pin compose Core + query-service images to tag matching SDK. Run cargo xtask live. Note 0.27 restart ride-through (RetryConfig::unavailable_window 20s, CHANGELOG:184-207) changes outage latency in oauth claim path. |
| `mod-rust-toolchain-1.100` | modernise | confirmed | sand | rust-toolchain 1.97.1 -> stable 1.100.1; MSRV declared three ways | Bump channel to 1.100.1; edit ADR 001 D2 (lines 18,48,159) + toolchain table 1494 same commit; fix README.md:11 (badge is toolchain, not MSRV) and :33. Before adding rust-version, derive real floor: max rust_version across deps via cargo metadata (allframe 1.89, tokio 1.85, ADR cites allsource-core 1.92 but allsource-core is not a dep per ADR:1483) and align .clippy.toml msrv with it. Fix new clippy findings workspace-wide. Runtime trixie-slim optional, separate concern (glibc/ca-certs check). |
| `mod-resend-rs-0.42` | modernise | confirmed | sand | resend-rs 0.39.0 -> 0.42.0 (three 0.x breaking minors) | Read 0.42.0 changelog, bump Cargo.toml:103 to 0.42.0, keep default-features=false + rustls-tls, update stale Cargo.toml:93-95 comment ('0.29.0, not the 0.30.0-rc1'), cargo deny check, xtask ci. Touches rv2-email + Cargo.toml/lock. |
| `mod-semver-compatible-lock-refresh` | modernise | confirmed | rock | Lockfile behind on semver-compatible releases | cargo update (or cargo update -p per crate); optionally raise floors posthog-rs 1.21, allframe 0.1.29 and update ADR 001:1481 allframe row; cargo deny check; xtask ci. Do after allsource bump to avoid double lock churn. |
| `hyg-workspace-lints-missing` | hygiene | confirmed | rock | No [workspace.lints]; forbid(unsafe_code) copy-pasted in 16 lib.rs, absent in 5 crates | [workspace.lints] rust.unsafe_code='deny' (not forbid) + #[allow(unsafe_code)] at xtask main.rs:476 and vertical_slice.rs:51 with set_var reason; or keep forbid and give apps/api + xtask own [lints] tables. lints.workspace=true in each first-party member, skip crates/better-auth-allsource (vendored, Cargo.toml:4,19-20 'byte-identical to upstream'). Delete 16 per-file forbid attrs. Clippy group choice = owner decision; allow->expect only where lint fires (expect on non-firing lint is itself a warning under -D warnings). |
| `hyg-dup-versions` | hygiene | confirmed | water | ~35 duplicated crate versions, mostly upstream-forced | No code action. Record baseline 38 in a ledger/doc if tracked; drop claim that posthog bump removes sha2 0.10. |
| `mod-idioms-already-current` | modernise | confirmed | rock | Edition-2024 idiom sweep: little left | None. Do not touch vendored crate. |
