# Slop audit — 2026-12-26

A read-only audit of `main` at `aa1ec5b` for the code LLM agents tend to add:
tests that cannot fail, wrappers that forward, comments that restate or narrate,
handling for impossible states, copies of the same logic, dead code and
ceremony. Nothing in the code was changed and no build was run.

840 raw findings; a prover per reader tried to show each one was needed and
rejected 54, leaving 649 confirmed after merging. They add up to **4,920
removable lines** once every line is counted once (504 overlapping lines were
dropped by the line-level dedup). 3,383 of those lines are low risk, 1,535
medium and 2 high. Duplicate logic is 3,810 of the 4,920 (77 %). The readers
also reported 119 real bugs; the provers confirmed 112, listed under
[Real bugs](#real-bugs). No legacy-compat shim survived proving: every
candidate was an event variant, fold arm, golden payload or deliberate `pub use`
kept for forks.

## Outcome

The findings were applied on this branch, rebased onto `main` at `e1455d9`.
The audit's text below is unchanged and still describes `aa1ec5b`; this
section records what became of it. Counts come from one ledger row per finding
kept by each lane.

| Lane | Files | Done | Kept | Deferred | Bugs fixed | Lines removed |
|---|---|---|---|---|---|---|
| kit | `crates/rv2-kit/**`, `crates/rv2-gallery/src/kit/**` | 535 | 90 | 9 | 95 | about 3,860 |
| affect | `crates/rv2-affect/**`, `rv2-ui`, `rv2-a2ui*`, the rest of `rv2-gallery` | 56 | 9 | 0 | 10 | about 590 |
| server | `apps/**`, the server crates, `tooling/**` | 52 | 10 | 5 | 3 | 275 |

The kit gallery's `policy_gate_funnel.rs:108` underflow had no owner in either
lane and was fixed separately, with a test, which makes 109 bugs fixed. The
gate on the final tree: `cargo xtask ci lint`, `ci build`, `ci test` (3,849
tests in 52 binaries) and `ci verify`.

**Public names kept.** Where a fix removed a `pub` function that a fork could
import, the function was put back with its tests:
`rv2_kit::components::agent_context_map::{side_slots, arc_positions,
tree_positions, list_step, RING_W, RING_H}` and, in `rv2_affect`,
`testimonial_wall::fit_columns`, `number_ticker::{roll_target,
column_offset_percent}`, `model_wheel::row_opacity`,
`message_actions::version_count` and `tooltip::has_label`. Every other shared
helper keeps its old name as a `pub use` or a one-line wrapper. A name-by-name
comparison of the `pub` items under `crates/*/src` and `apps/*/src` against
`main` finds none missing.

**Deferred for the owner** (auth, billing, member data, and the j/k clamps,
which change behaviour):

- `crates/rv2-shared/src/config.rs:219-220`: the untrimmed `GOOGLE_CLIENT_ID`
  and `GOOGLE_CLIENT_SECRET`, and the copy of the trimming logic.
- `apps/api/src/infrastructure/auth/middleware.rs:3-5`, `better.rs:8`: history
  comments; `oauth_routes.rs:317`: a pass-through wrapper.
- `crates/rv2-kit/src/screens/settings_members_teams.rs:442-476`: bulk
  "Change role" always sends `member`, and bulk "Remove" skips its confirmation
  and leaves the rows in place.
- `crates/rv2-kit/src/screens/settings_profile.rs:352`, `:496`: the email and
  password handlers receive `()`.
- `crates/rv2-kit/src/screens/settings_billing.rs:398`: a copy in the billing
  view.
- The j/k clamp copies in `agent_schedule_board.rs:309`,
  `agent_skill_library.rs:361` and `agent_task_list.rs:423`.

**Behaviour a host or user will notice:**

- `rv2_affect::dom::next_id` derives ids from the component's scope, so
  server-rendered pages hydrate with the ids the client looks up. The id
  strings differ from before.
- `apps/web` copies to the clipboard through
  `rv2_affect::dom::copy_to_clipboard`, and no longer enables the web-sys
  `Clipboard` and `Navigator` features.
- `cargo xtask` rejects an impossible `PUBLIC_LAST_MODIFIED` date such as
  `2026-02-31`, and the Cloudflare receipt check refuses any duplicate
  deployment timestamp, not only one equal to the running maximum.
- The live `core_contract` B4 test asserts the event types Core actually emits,
  so it can now fail where it used to pass.
- `rv2-kit` keyboard handling: arrow, Home and End move DOM focus with the
  selection in `agent_question_card`; shortcuts no longer fire while typing in
  `agent_question_card`, `branch_choice_map`, `agent_action_log` or the skill
  library search; `branch_choice_map` J/K follow the spec; Ctrl or Cmd with
  A/R/S/E no longer decides an item in `decision_review_queue`; arrow keys move
  rows in `agent_action_log` and `agent_memory_manager`.
- `rv2-kit` text: `case_plan_board` shows `h:mm:ss` past an hour;
  `parallel_probe_feed` says "now" instead of "0s ago"; spend in
  `worker_fleet_panel` and `tool_call_network` goes through the host's
  `format_spend`; `research_run_board` says "1 section written".
- Closing the active tab in the assistant sidebars selects its neighbour;
  `revenue_chat_analyst` no longer seeds its turns once at mount; the gallery's
  analytics demos label their mode "Data".
- `rv2_affect::dialog::Dialog` reopened within 200 ms stays open; `tree_view`
  `*` expands every sibling; `reaction_bar` shows 999,600,000 as "1B".

**Checked in Chrome** on `dx serve --ssg`: all 372 `/components/*` pages
load with no page or console error; "Copy import" puts the import line on the
clipboard; the policy funnel's `1h` range shows 1,040 requests where `main`
panics; `branch_choice_map` J and K page forward and back; Ctrl+A and Cmd+A do
not decide in `decision_review_queue` while A does; arrow, Home and End move
focus with the selection in `agent_question_card`. The rsx merges render all
204 gallery demos byte-identical to before. The remaining keyboard and focus
changes are covered by tests only.

## Method

- **Catalog.** A web search turned published examples of agent-written slop
  into twelve categories with Rust, Dioxus and Axum heuristics. The condensed
  catalog and its sources are [below](#slop-catalog).
- **Readers.** 34 readers read 1,016 source and test files (292,963 lines)
  against the catalog, one shard each; 1,102 file reads counting the sweeps.
  Four cross-shard sweeps then looked for copies that span crates (formatters,
  hashes, test helpers, xtask scaffolding).
- **Provers.** Every finding went to a second agent whose job was to prove the
  code is needed. It checked callers beyond imports: config, entry points,
  `build.rs`, `xtask`, macros, wasm entry points, the gallery, tests, the
  kit-eval and colour ratchets, and anything a fork installs. This repository
  is a template: a `pub` item with no in-repo caller may still be fork surface.
  Following the round-2 R5 rule, a duplicated `pub` name is kept as a
  `pub use` re-export; line counts assume that.
- **Dedup.** Findings were merged so each source line counts once. Counts are
  reader and prover estimates of net removable lines, not a diff.
- **Excluded by rule.** `target/`, generated files (`docs/design-system/kit-index.*`,
  `library-index.json`, `kit-graph.json`, CSS outputs), golden payloads, event
  variants and fold arms, and the frozen A2UI catalog.

### Limits

- No code changed, no build, no test run, no browser. Anything a compiler would
  show (an unused import after a removal, a `dead_code` warning) is inferred.
- Every reader lane finished; none was left incomplete.
- Each of the 34 shard readers reported reading every file in its shard in
  full (its `files_read` equals the shard's file count, 1,016 in all). That is
  the readers' own report; the tool-call logs were not audited file by file.
- The four cross-shard sweeps did not read whole files. They grepped for
  helper families and read the matching sites or function bodies, so a copy
  the grep patterns missed is not counted. The sweeps did not open
  `vendor/better-auth/Cargo.toml`, `tooling/xtask/tests/*.rs`,
  `tooling/isa/tests/{index,isa}.rs`, the Cloudflare receipt examples, the
  `collection-dx.sha256` pin or the kit ratchet files; the shard readers did
  read the `.rs` files among them.
- Data and lock files (`*.json`, `*.txt`, `*.sha256`, `Cargo.lock`) were not
  in any shard.
- Callers and tests of reported `pub` functions were not all checked; where a
  name is `pub`, the count assumes it stays as a `pub use`.

## Slop catalog

Background numbers, from search summaries rather than primary pages:
GitClear studied 153M changed lines in 2024 and 211M in 2025; 2024 was the
first year copy-paste exceeded refactoring, and its 2026 report puts duplicated
blocks at 73.0 per million changed lines (40.3 in 2023) with moved code down
from 21 % to 3.8 % [1][2]. An Amazon study of 6,790 SWE-bench agent patches
found them often several times larger than the reference fix [12]. A January
2026 Stack Overflow post reports AI-written PRs carry about 2x the defensive
checks and 1.7x the bugs [9]. No Rust- or Dioxus-specific study was found; the
Rust heuristics are ours.

| Type | Definition | Rust/Dioxus/Axum signals | Sources |
|---|---|---|---|
| test-cannot-fail | green whatever the code does | `#[test]` with no assert; `let _ = f();` as the body; `#[ignore]` with no runner; `#[should_panic]` without `expected`; `Option` comparisons where `None` passes | [4][5][6] |
| tautological-test | asserts what the test just built | struct literal then same field; fixture counts; `f(x) == f(x)`; non-empty HTML only | [3][4] |
| passthrough-wrapper | forwards with the same arguments | one-caller `fn f(a) { g(a) }`; `a != b` wrappers; component that only renders its child | [10][11][12][13] |
| restating-comment | says what the next line does | `/// Returns the foo`; rsx label comments | [7][8][15] |
| history-comment | narrates the edit | "previously", "used to", "ported from", provenance of another repo | [16] |
| legacy-compat | shims for callers that never existed | `#[serde(alias)]` never on the wire; `*_legacy`; env fallback chains | [14] |
| impossible-case | handles states the types exclude | guard inside a branch that already excludes it; `unwrap_or` on a value always `Some`; fallback arm over a closed table | [10][13][17] |
| duplicate-logic | same logic 2-3x | formatter and hash copies; repeated rsx blocks; copied handlers | [1][2] |
| dead-code | nothing reaches it | `pub fn` called only by its own test; props and fields never read | [16] |
| speculative-generality | knobs nobody turns | params always passed the same value; closures only given one value | [12] |
| masking-error-handling | failure made invisible | `unwrap_or_default`, `let _ =` on `Result`, `Err(_) => Ok` | [9][11] |
| boilerplate-bloat | ceremony with no behaviour | clones of `Copy` values, prop aliases, redundant `#[serde(default)]`, re-imports | [12][13] |
| other | false or placeholder docs, over-broad diffs | doc claims something is not implemented when it is | [7][8][12] |

Sources:

1. https://thenewstack.io/ai-coding-duplication-rose/
2. https://arc.dev/developer-blog/impact-of-ai-on-code/ ; https://gwern.net/doc/ai/nn/transformer/gpt/codex/2024-harding.pdf
3. https://arxiv.org/html/2410.10628v2 ; https://arxiv.org/pdf/2506.14297
4. https://thenewstack.io/?p=22846164 ; https://dev.to/sofiabennett84/when-generated-tests-pass-but-dont-protect-a-practical-look-at-ai-produced-unit-tests-1gil
5. https://arxiv.org/html/2511.21654v1
6. https://lesswrong.com/posts/GHrqBKr8GLpbce6mN/door-s-locked-try-the-window
7. https://tessl.io/registry/skills/github/gitlabhq/orbit-knowledge-graph/remove-llm-comments ; https://arxiv.org/pdf/2406.14836
8. https://docs.rs/crate/antislop/latest ; https://github.com/CodeDeficient/KarpeSlop ; https://pypi.org/project/ai-slop-detector/ ; https://docsearch.algolia.com/mcp/docs/repo/scanaislop/aislop ; https://github.com/dabit3/deslop
9. https://kenrinzero.github.io/ai-code-audit-taxonomy/taxonomy/patterns/swallowed-exceptions/ ; https://dev.to/radpdx/14-patterns-ai-code-generators-get-wrong-and-how-to-catch-them-45l9 ; https://stackoverflow.blog/2026/01/28/are-bugs-and-incidents-inevitable-with-ai-coding-agents/
10. https://hn.svelte.dev/item/45530486 ; https://zenn.dev/tenormusica/articles/karpathy-llms-fear-exceptions
11. https://notes.billmill.org/link_blog/2026/06/The_Coming_Loop.html ; https://arxiv.org/pdf/2309.15606
12. https://arxiv.org/pdf/2612.04613 ; https://jardle.substack.com/p/coding-agents-break-4-rules-a-65
13. https://levelup.gitconnected.com/fixing-over-engineering-in-llm-coding-agents-12e31ec83e9b ; https://dev.to/funsize_engineer/signs-of-ai-code-48jd
14. https://claudeissues.com/issue/2488-persistent-backwards-compatibility-insertion-despite-user-rejection ; https://claudeissues.com/issue/7614-bug-backward-compatibility-persists-despite-explicit-disable-request ; https://claudeissues.com/issue/30957-bug-model-ignores-backward-compatibility-constraints-in-claude-md
15. https://vibehackers.io/claude-code/agents/slop-remover
16. https://dev.to/tacoda/the-code-nobody-will-delete-3o79 ; https://forum.cursor.com/t/cursor-ai-dead-code-problem-30-of-my-6000-lines-are-trash-need-help-for-permanent-cleanup/96964 ; https://github.github.com/gh-aw/blog/2026-05-28-agent-of-the-day/ ; https://www.uber.com/nl/en/blog/ai-code-cleanup/ ; https://arxiv.org/html/2602.17091
17. https://www.boristhebrave.com/2026/04/17/good-software-doesnt-double-check/ ; https://www.lesswrong.com/posts/TsDcAZJB9sdj57KCo/beware-llms-pathological-guardrailing

Catalog limits: most claims come from search summaries; the GitClear 2026
numbers, the claudeissues full text and Karpathy's original post were not
fetched.

## Totals by type

| Type | Findings | Removable lines | Low | Medium | High |
|---|---:|---:|---:|---:|---:|
| duplicate-logic | 413 | 3,810 | 2,661 | 1,147 | 2 |
| dead-code | 49 | 331 | 103 | 228 | 0 |
| boilerplate-bloat | 50 | 220 | 214 | 6 | 0 |
| tautological-test | 21 | 197 | 91 | 106 | 0 |
| passthrough-wrapper | 34 | 114 | 85 | 29 | 0 |
| impossible-case | 29 | 97 | 90 | 7 | 0 |
| history-comment | 18 | 44 | 44 | 0 | 0 |
| speculative-generality | 11 | 41 | 29 | 12 | 0 |
| other | 15 | 28 | 28 | 0 | 0 |
| test-cannot-fail | 5 | 19 | 19 | 0 | 0 |
| masking-error-handling | 1 | 13 | 13 | 0 | 0 |
| restating-comment | 3 | 6 | 6 | 0 | 0 |
| legacy-compat | 0 | 0 | 0 | 0 | 0 |
| **Total** | **649** | **4,920** | **3,383** | **1,535** | **2** |

Pipeline: 1,102 file reads, 840 raw findings, 649 confirmed, 54 rejected as
needed, 504 overlap lines dropped. Bugs: 119 reported, 112 confirmed.

Risk means: **low** is private or test-only code where the compiler or an
existing test catches a wrong edit; **medium** touches a `pub` kit item (keep
the name as `pub use`), a test that must be retargeted, the kit-eval ratchet,
or runtime keyboard, focus or animation behaviour that the gate does not
render and that needs a browser check; **high** changes boot or auth
behaviour.

The family tables below list per-row estimates from readers and provers.
Some rows overlap (a family row and its single-site rows); the totals table is
the deduplicated count.

## Real bugs

Found while reading; each was checked by a prover. What became of each is in
[Outcome](#outcome).

### apps, rv2-shared, rv2-allsource, tooling

| file:line | Bug | Failure scenario | Prover reason |
|---|---|---|---|
| `crates/rv2-shared/src/config.rs:220` | `GOOGLE_CLIENT_ID`/`SECRET` not trimmed, unlike every other variable | `GOOGLE_CLIENT_ID=' '` boots with a blank OAuth client; sign-in fails at Google instead of at boot | `optional()` :155 and the OAuth secret :268 trim; this path filters `!is_empty` only. Auth: waits for owner |
| `crates/rv2-allsource/tests/core_contract.rs:583` | B4 probes `content.post.updated`, never emitted | Core rewriting `content.post.edited` or `identity.user.profile_updated` keeps B4 green while folders stop matching | emitted set at `rv2-events/src/wire.rs:36`; already open in `docs/review/003-whole-repo-review.md:158` |
| `apps/app/src/routes.rs:3` | doc names `AppShell` over `GET /auth/get-session`; real gate is `Shell` over `/me`, and `/auth/get-session` is unmounted | a fork following the doc gets 404 and every user is sent to `/login` | doc-only; `better.rs:68` disables `/get-session` |
| `tooling/xtask/src/discovery.rs:421` | `validate_date` accepts day 1-31 for any month | `PUBLIC_LAST_MODIFIED=2026-02-31` writes an invalid `<lastmod>` into every sitemap URL | `chrono::NaiveDate::parse_from_str` rejects it and is already used in `cloudflare_assets.rs:173` |

### rv2-affect and rv2-gallery

| file:line | Bug | Failure scenario | Prover reason |
|---|---|---|---|
| `crates/rv2-affect/src/dialog.rs:155` | close timer not cancelled on reopen | open, close, open inside 200 ms: the old task runs `release_js` and `shown=false`; dialog vanishes while `open` is true | no generation token, unlike hover_card and dropdown |
| `crates/rv2-affect/src/illustrations/integration_grid.rs:66` | `n - 2` underflows for `columns < 2` | `columns: 1` panics in debug; release wraps and allocates until OOM | `pub u8` prop with no clamp |
| `crates/rv2-affect/src/decision_inbox.rs:155` | missing state rendered open but `next_folded` treats it as folded | a decision added after mount: answering opens the already-open row, the real next stays collapsed | state seeded once at :129 |
| `crates/rv2-affect/src/comment_thread.rs:356` | reply id `m-{t}` collides when `now_ms` falls back to 0 | strict CSP refuses eval, every reply gets `m-0`: duplicate rsx keys and shared toggles | fallback at :110 |
| `crates/rv2-affect/src/illustrations/region_dach.rs:303` | `onfocusout` closes the menu on focus moving inside it | Chrome: click trigger, effect focuses the listbox, focusout bubbles, menu closes at once | no `relatedTarget` check; not verified in a browser |
| `crates/rv2-affect/src/segmented_control.rs:374` | prints `-0` | `Number(-0.0004)` renders "-0" | `number_input.rs:91` guards this, this file does not |
| `crates/rv2-affect/src/reaction_bar.rs:102` | rounding guard covers K only | `short_count(999_600_000)` gives "1000M" not "1B" | guard is `10_000..1_000_000` only |
| `crates/rv2-affect/src/tree_view.rs:416` | `*` ExpandAll opens only the last sibling | `set_open` clones the render-time `open` each call; only z of [x,y,z] opens | fix: union once, set once |
| `crates/rv2-gallery/src/affect/navigation.rs:379` | `default_selected "cargo"` names no node | demo shows no initial selection | gallery only |
| `crates/rv2-gallery/src/kit/components/branch_choice_map.rs:101` | output reporter never updates | picking a branch leaves `data-out="branch-choice-map"` empty | no `on_select` wired; `last` never set |
| `crates/rv2-gallery/src/kit/components/policy_gate_funnel.rs:108` | `mask_passed - 1_000 - 520` underflows on the 1h range | pick "1h": 991 - 1520 on `u64` panics in debug, wraps in release | `Part.value: u64` |

### rv2-kit agents and blocks

| file:line | Bug | Failure scenario | Prover reason |
|---|---|---|---|
| `crates/rv2-kit/src/agents/overnight_run_digest.rs:576` | revert/reapply ignore `acted_keys`/`reverted_keys` | card shows Acted with a Revert button; click is a no-op | transition computed from overrides only; same at :593 |
| `crates/rv2-kit/src/agents/editable_step_plan.rs:237` | DOM ids not instance-scoped | two plans on a page: Alt+Arrow focus jumps into the other plan | no `next_id()`; ids at :368, :431, :450 |
| `crates/rv2-kit/src/agents/delegation_card_tree.rs:392` | card and listbox ids not scoped | two trees sharing an agent id focus each other's cards | :487, :867 |
| `crates/rv2-kit/src/agents/background_task_inbox.rs:472` | column and card ids not scoped | second inbox's `aria-labelledby` names the first's heading | root uses `next_id`, children do not |
| `crates/rv2-kit/src/agents/baton_pass_log.rs:527` | fixed ids | two logs resolve ARIA to the first | :643 too |
| `crates/rv2-kit/src/agents/co_editing_presence.rs:423` | insertion with `removal: Some("")` gets no focusable mark | proposal unreachable by keyboard | `proposal_label` :300 already filters empty removal |
| `crates/rv2-kit/src/agents/run_process_lanes.rs:874` | lane aria-label "Ana, " when role is None | screen reader reads a dangling comma | `step_card` :657 does it right |
| `crates/rv2-kit/src/agents/sub_run_tree.rs:247` | controlled fold toggle builds from `folded_local` | `folded_keys=[a]`, toggle b: host gets `[b]`, a dropped | `step_progress_list.rs:245` does it right |
| `crates/rv2-kit/src/agents/tool_call_network.rs:582` | recent window lacks `sent_at <= now` | no clock: every link busy and every error flashes; also counts future exchanges | same at :602 |
| `crates/rv2-kit/src/agents/tool_call_network.rs:664` | card spend and text summary ignore `format_spend` | EUR host sees `$` in cards and the screen-reader list | header :514 uses it; :286 does not |
| `crates/rv2-kit/src/agents/worker_fleet_panel.rs:574` | sub-agent spend hard-codes `$` and shows `$0.00` for None | host format ignored | :324 uses `format_spend` |
| `crates/rv2-kit/src/agents/single_agent_stage.rs:411` | dialog label uses raw key | "Details of tool:github" read aloud | :614 |
| `crates/rv2-kit/src/agents/transit_route_map/render.rs:338` | interchange counts visits, not routes | route [a,b,a] draws two rings and calls a an interchange | `route_model` does not dedup |
| `crates/rv2-kit/src/blocks/sales_metrics_panel.rs:389` | passes `delta_percent.abs()` | a -5 % change shows an up arrow in good tone | `metric_tile.rs:165` |
| `crates/rv2-kit/src/blocks/client_workspace.rs:529` | Post button sends `references: Vec::new()` | same note via Enter carries refs, via Post loses them | Enter path :481-493 resolves them |
| `crates/rv2-kit/src/blocks/client_workspace.rs:486` | bare `@` matches the first report | "email me @ 5pm" attaches a report | `starts_with("")` |
| `crates/rv2-kit/src/blocks/agent_timeline_overview.rs:93` | `u64::clamp(from,to)` panics when from > to | `last_seen_at > now_ms` kills the render | :103, :212 underflow too |
| `crates/rv2-kit/src/blocks/kanban_task_board.rs:1025` | keyboard move announces card id | "Moved st-214" instead of the column | drag path :505 is right |
| `crates/rv2-kit/src/blocks/run_tree_inspector.rs:263` | `aria-level` hard-coded "1" | nested rows announce level 1 | overrides DOM-computed level |

### rv2-kit components

| file:line | Bug | Failure scenario | Prover reason |
|---|---|---|---|
| `crates/rv2-kit/src/components/branch_choice_map.rs:278` | J/K reversed vs spec | J on fork 1 of 3 stays at 1 | spec `branch-choice-map.md:50` |
| `crates/rv2-kit/src/components/branch_choice_map.rs:262` | shortcuts fire while typing in the custom textarea | typing "2" picks branch 2 and the digit is lost | no `stop_propagation` at :456 |
| `crates/rv2-kit/src/components/agent_question_card.rs:282` | shortcuts hijack the free-text input | typing "3 days" answers choice 3 | Home/End/arrows prevented too |
| `crates/rv2-kit/src/components/agent_question_card.rs:148` | `reveal_token` focuses row 0, doc says selected row | selection reset to 0 on reveal | doc :7 |
| `crates/rv2-kit/src/components/file_drop_area.rs:281` | uploads never enter Uploading | row shows "Starting" at 0 % until Done | only retry :460 and demo :332 set it |
| `crates/rv2-kit/src/components/decision_review_queue.rs:697` | Ctrl/Cmd+A/R/S/E decide items | Cmd+A approves the item | modifiers checked only for z at :665 |
| `crates/rv2-kit/src/components/decision_review_queue.rs:704` | `e` opens the editor without seeding the draft | submit sends empty or stale `edited_text` | button seeds at :586 |
| `crates/rv2-kit/src/components/context_treemap.rs:288` | free-space label uses width as share | 100 % wide x 20 % tall announces "100%" | share is w*h/100 |
| `crates/rv2-kit/src/components/change_replay.rs:428` | bars zero when only removals | every row width 0 | gate tests `added`, bar measures added+removed |
| `crates/rv2-kit/src/components/charge_phase_builder.rs:192` | only the last discount/minimum counts | second discount row editable but ignored | :194 same for Minimum |
| `crates/rv2-kit/src/components/connector_settings_card.rs:231` | Discard reverts `is_enabled` without telling the host | host stays disabled | toggle :146 calls the handler |
| `crates/rv2-kit/src/components/grounded_reply.rs:379` | opener id off by one | Escape from card 2 focuses card 1 | :600 same mismatch |
| `crates/rv2-kit/src/components/grounded_reply.rs:599` | duplicate ids for a repeated citation | [1] twice gives two `...-cite-1-0` | |
| `crates/rv2-kit/src/components/live_voice_call_card.rs:516` | checkbox override keyed by DOM id, read by item id | check mark never toggles | `model.rs:392` |
| `crates/rv2-kit/src/components/inter_agent_message_feed.rs:891` | preview dialog never gets focus | Escape does nothing, no focus trap | `aria-modal` without a trap |
| `crates/rv2-kit/src/components/inline_drafting_assistant.rs:99` | identical consecutive replies dropped | "Writing…" forever | `seen_reply` never cleared |
| `crates/rv2-kit/src/components/guarded_decision_flow.rs:503` | `live_threshold` desyncs from the prop | autoplay reports routes at the old threshold | set only on nudge :606 |
| `crates/rv2-kit/src/components/model_failover_flow.rs:212` | `$0.0000` when no attempt has a cost | contradicts the `Attempt` doc | :128, :180 |
| `crates/rv2-kit/src/components/pending_decision_stack.rs:268` | focus targets `{item_id}-approve`, button is `{component_id}-approve` | focus lost to body after a decision | spec wants the next primary control |
| `crates/rv2-kit/src/components/pending_decision_stack.rs:485` | Revise focuses a button that unmounts | textarea not focused; Escape focuses before re-render | use `focus_after_frame` |
| `crates/rv2-kit/src/components/multi_step_wizard_form.rs:234` | `go_next` ignores controlled `current_index` | `current_index=2` validates step 0 and goes back | |
| `crates/rv2-kit/src/components/quota_load_scheduler.rs:736` | drag width read before the measure resolves | first drag moves 2x the pointer | doc :15 claims measured on pointer down |
| `crates/rv2-kit/src/components/quota_load_scheduler.rs:611` | polyline key collides for 7+ runs | Dioxus mis-diffs curves | slot = index % 6 + 1 |
| `crates/rv2-kit/src/components/parallel_work_grid.rs:285` | Up/Down step 8 cells in an auto-fill grid | 20 columns: ArrowDown moves along the row | CSS `repeat(auto-fill, …)` |
| `crates/rv2-kit/src/components/parallel_edit_overlap_grid.rs:275` | `end - start + 1` underflows | `line_range (40,10)` panics in debug | `u32` |
| `crates/rv2-kit/src/components/segmented_bar_explorer.rs:426` | listbox keydown unreachable | keyboard user cannot pick an option | focus never moves into the `ul` |
| `crates/rv2-kit/src/components/run_cost_breakdown.rs:422` | `on_detail_change` always sends `None` for the step | host gets `(Some("a"), None)` | spec wants the step |
| `crates/rv2-kit/src/components/sheet_grid.rs:517` | Enter/F2 indexes columns unchecked | empty columns + rows: panic | |
| `crates/rv2-kit/src/components/session_packing_planner.rs:468` | auto reveal runs once | task added after settle stays in the pile | `settled_once` skips |
| `crates/rv2-kit/src/components/transient_notice_stack.rs:246` | hidden notices tick down | notices 4-5 expire unseen | doc :5-6 says frozen |
| `crates/rv2-kit/src/components/transient_notice_stack.rs:389` | window keydown listener never removed | listeners accumulate per mount | no cleanup |
| `crates/rv2-kit/src/components/task_relay_playback.rs:613` | card cost sums non-finite values | "$NaN" | header and log filter them |
| `crates/rv2-kit/src/components/wait_chain_timeline.rs:751` | base state frozen at mount | a span on a new lane never renders | `use_hook` |
| `crates/rv2-kit/src/components/working_trail_panel.rs:134` | `step_pause == 0` init undone by the mount effect | trail flashes empty and re-animates | comment :84 |

### rv2-kit screens and illustrations

| file:line | Bug | Failure scenario | Prover reason |
|---|---|---|---|
| `crates/rv2-kit/src/screens/agent_action_log.rs:449` | shortcuts fire while typing in search | typing "u" undoes the open step; "/" cannot be typed | `agent_memory_manager.rs:383` stops propagation |
| `crates/rv2-kit/src/illustrations/dictation_capture_panel.rs:90` | NaN passes `loudness()` | glow jumps to Strong | `bar_heights` :79 guards NaN |
| `crates/rv2-kit/src/screens/agent_memory_manager.rs:337` | j/k keep another memory's draft | Enter saves A's draft into B | row click :538 clears it |
| `crates/rv2-kit/src/screens/agent_memory_manager.rs:9` | doc claims arrow-key navigation | arrows do nothing | same false claim `agent_action_log.rs:15` |
| `crates/rv2-kit/src/screens/agent_memory_manager.rs:411` | new id `new-{len+1}` collides | after a forget or a double submit | |
| `crates/rv2-kit/src/screens/agent_roster.rs:449` | pending pause never cleared | host resumes, card still shows Paused | doc :8-9 promises it clears |
| `crates/rv2-kit/src/screens/agent_roster.rs:570` | panel mark renders the full name | circle shows "Research Bot" | card :464 uses the mark |
| `crates/rv2-kit/src/screens/agent_schedule_board.rs:416` | Next ignores skipped runs | row still names the skipped run | `next_runs(.., &[], ..)` |
| `crates/rv2-kit/src/screens/agent_schedule_board.rs:571` | panel Pause does not update local state | button still says Pause | switch path :455 does |
| `crates/rv2-kit/src/screens/agent_task_list.rs:459` | tab arrows only on the Done tab | ArrowRight on Active does nothing | |
| `crates/rv2-kit/src/screens/assistant_chat_progress_panel.rs:401` | Progress heading has `aria-expanded`, no `onclick` | click does nothing | |
| `crates/rv2-kit/src/screens/ai_spend_chat_planner.rs:558` | trend range `end == start`, split uses `end = i+1` | half-open host gets an empty range | same type, two conventions |
| `crates/rv2-kit/src/screens/ai_spend_chat_planner.rs:707` | label hard-coded "Six-month" | 12 months mislabelled | |
| `crates/rv2-kit/src/screens/agent_skill_library.rs:572` | id `own-{name}` collides | two "Digest" skills toggle together | |
| `crates/rv2-kit/src/screens/agent_run_timeline.rs:299` | appends " s" to an m:ss label | "1:05 s" | |
| `crates/rv2-kit/src/screens/ai_workspace_home.rs:256` | empty checked before loading | skeleton hidden while loading | |
| `crates/rv2-kit/src/screens/autonomous_run_workspace.rs:554` | Keep running focuses a missing id | focus to body | Stop button has no id |
| `crates/rv2-kit/src/screens/assistant_chat_sidebars.rs:1001` | closing any tab sets active to index-1 | close C while on A jumps to B | |
| `crates/rv2-kit/src/screens/assistant_start_page.rs:494` | close moves selection even if the tab was inactive | close Y while on New jumps to X | |
| `crates/rv2-kit/src/screens/autonomy_settings.rs:652` | Enter saves another rule's draft | B's limit saved as A's 50 | shared draft signal |
| `crates/rv2-kit/src/screens/automation_canvas.rs:580` | self-link says "already linked" | no link exists | `connect` None for source == target |
| `crates/rv2-kit/src/screens/automation_canvas/model.rs:257` | `spoken_duration` never singularizes | "1 minutes 1 seconds" | announced :1274, :2129 |
| `crates/rv2-kit/src/screens/assistant_persona_step.rs:196` | empty name greeting | "Hi, I'm . How can I help?" | `assistant_naming_step::greeting` handles it |
| `crates/rv2-kit/src/screens/folder_detail.rs:268` | type-ahead buffer never times out | "r" then later "b" finds nothing | spec `folder-detail.md:46` |
| `crates/rv2-kit/src/screens/revenue_chat_analyst.rs:253` | turns seeded once, `working` never cleared | answers never show; "Reading sources…" forever | |
| `crates/rv2-kit/src/screens/prompt_test_board.rs:384` | unplaced Remove shows `after` | "Remove: " with no text | should show `before` |
| `crates/rv2-kit/src/screens/prompt_test_board.rs:380` | second change on the same text vanishes from the text view | neither placed nor listed | module doc :6 |
| `crates/rv2-kit/src/screens/settings_personal_preferences.rs:386` | focuses a missing id | link button does nothing | |
| `crates/rv2-kit/src/screens/settings_personal_preferences.rs:154` | `apply()` does not update `last_saved` | blur re-saves | |
| `crates/rv2-kit/src/screens/settings_model_access.rs:645` | key provider defaults to "custom" | untouched select submits "custom" | |
| `crates/rv2-kit/src/screens/settings_model_access.rs:426` | custom model id not deduped | two "My Model" toggle together | |
| `crates/rv2-kit/src/screens/settings_members_teams.rs:449` | bulk Change role always sends "member" | admins demoted with no choice | permissions UI: waits for owner |
| `crates/rv2-kit/src/screens/settings_members_teams.rs:476` | bulk Remove skips confirm and leaves rows | status says removed, rows stay | deletes data: waits for owner |
| `crates/rv2-kit/src/screens/settings_members_teams.rs:231` | indeterminate state counts every checkbox in the document | wrong header state with two tables | |
| `crates/rv2-kit/src/screens/settings_profile.rs:352` | email and password handlers receive `()` | host never sees the typed values | :496 too. Auth UI: waits for owner |
| `crates/rv2-kit/src/screens/settings_workspace_security.rs:252` | duplicate domain accepted | remove deletes both | |
| `crates/rv2-kit/src/screens/settings_workspace_security.rs:127` | accepts `+`-signed octets | "+10.0.0.1/+8" stored | `u8::from_str` accepts "+" |
| `crates/rv2-kit/src/screens/step_item_review.rs:431` | stream task not cancelled | words flicker, old text announced | |
| `crates/rv2-kit/src/screens/workspace_setup_checklist.rs:563` | Skip rendered on the last step, does nothing | dead control | |
| `crates/rv2-kit/src/screens/workspace_setup_checklist.rs:444` | only the first rejected address kept | "bad2" silently dropped | |

### Tests that pass when they should not

| file:line | Bug | Failure scenario | Prover reason |
|---|---|---|---|
| `crates/rv2-kit/tests/components/period_picker.rs:180` | `Some(x) > None` is true | comparison group removed, test green | `expect()` both, then compare |
| `crates/rv2-kit/tests/components/transient_notice_stack.rs:35` | `None < Some(_)` is true | children dropped, test green | |
| `crates/rv2-kit/tests/components/transient_notice_stack.rs:17` | "two live regions" asserts one | assertive region deleted, test green | |
| `crates/rv2-kit/tests/components/research_run_board.rs:314` | asserts "1 sections written." | locks in a plural bug | `research_run_board.rs:171` |

## Findings by type

### duplicate-logic (413 findings, 3,810 lines)

#### Shared text and number helpers in rv2-kit and rv2-affect

The largest group. `crates/rv2-kit/src/internal/text.rs` already holds
`initial_of`, `initials`, `plural`, `clock_secs` and `day_clock`; most rows
below are copies that predate or ignore it. Keep each `pub` name as a
`pub use` or one-line wrapper.

| Family and sites | Lines | Risk | What | Why removable (prover) |
|---|---:|---|---|---|
| Hand-rolled `class_list`: `rv2-affect/src/blocks/logo_marquee.rs:338`, `testimonial_wall.rs:404`; kit `consent_request_card.rs:308`, `grounded_reply.rs:263`, `inline_drafting_assistant.rs:111`, `inline_edit_review.rs:244`, `pending_decision_stack.rs:535`, `prompt_input_bar.rs:229`, `run_control_composer.rs:172`, `source_linked_answer.rs:127`, `trust_level_selector.rs:127`, `screens/workspace_frame_inset.rs:231` | 48 | low | `if x.is_empty() { "kit-…" } else { format!(…) }` | byte-equal to `rv2_affect::dom::class_list` (dom.rs:76), re-exported by `crate::internal` |
| `initial_of` copies (empty fallback): `agents/background_task_inbox.rs:533`, `agents/delegation_card_tree.rs:302,576`, `agents/sub_run_tree.rs:356`, `components/deliberation_digest.rs:299` (+ `connector_settings_card.rs:114`), `components/run_time_window.rs:415`, `components/wait_chain_timeline.rs:552`, `screens/assistant_chat_progress_panel.rs:182`, `screens/delegated_run_chat.rs:61`, `screens/workspace_frame_inset.rs:254` | 52 | low | first letter uppercased | same output as `internal::text::initial_of`; round 2 merged siblings |
| `?`-fallback monogram copies: `agents/parallel_probe_feed.rs:198`, `agents/run_timeline_rows.rs:293`, `agents/run_call_flame_graph/model.rs:604` (pub, medium), `components/task_relay_playback.rs:403`, `components/interruptible_answer_stream.rs:491` (via `agent_clash_map.rs:322`), `components/research_run_board.rs:260` (`tile_letter` = `agent_letter`), `screens/team_run_waterfall.rs:437,627` | 35 | low | `?` variant of `initial_of` | byte-identical to `single_run_status_card::initial_of` |
| Two-letter initials: `rv2-affect/src/email_draft.rs:64`, `comment_thread.rs:77`; kit `illustrations/inspected_agent_card_scene.rs:191` | 20 | medium | same `split_whitespace().take(2)` body | keep one; others `pub use` (tests call both names) |
| Thousands grouping, kit: `blocks/single_agent_dashboard.rs:239`, `agents/work_item_rotator.rs:295`, `agents/run_call_flame_graph/model.rs:551`, `agents/agent_folder_browser/helpers.rs:337`, `screens/agent_spend_overview.rs:128` (needs a `&str` helper), `screens/team_run_waterfall.rs:323`, `components/variant_test_card.rs:128`, `components/deliberation_digest.rs:279`, `components/guarded_decision_flow.rs:314`, `components/interruptible_answer_stream.rs:325`, `components/policy_gate_funnel.rs:215`, `components/daily_tool_usage_field.rs:70`, `components/run_timing_waterfall.rs:243`, `components/sheet_grid.rs:285`, `screens/revenue_overview.rs:169` | 144 | medium | comma every three digits, 15 copies | one `u64` helper in `internal::text`. Do not reuse `rv2_affect::pagination::group_digits(usize)`: it truncates `u64` on wasm32. `revenue_overview` differs at `.5` ties and `+inf` |
| Thousands grouping, rv2-affect: `reaction_bar.rs:110` (= `pagination.rs:54`), `badge.rs:129`, `text_area.rs:18`, `number_input.rs:84` (+ `motion/number_ticker.rs:36`, `segmented_control.rs:367`) | 34 | medium | same loop | keep `pagination::group_digits`, wrap the rest; float formatters need a string-based helper |
| x31 string hash to slot or hue: `agents/agent_clash_map.rs:315`, `agents/sub_run_tree.rs:177`, `components/research_run_board.rs:253`, `components/run_time_window.rs:266`, `components/access_grant_prompt.rs:167` (+ `annotation_sidebar.rs:146`, `assistant_memory_manager.rs:93`), `components/interruptible_answer_stream.rs:495`, `components/grounded_field_extraction_map.rs:126`, `agents/parallel_probe_feed.rs:191`, `agents/run_timeline_rows.rs:286`, `agents/run_process_lanes.rs:451`, `agents/single_run_status_card.rs:46` | 48 | medium | `fold(wrapping_mul(31)) % 6 + 1` or `% 360`, ~17 copies | one `internal::str_hash`; hue copies call `delegation_card_tree::accent_hue`. Output must stay byte-identical or identity colours shift. `step_loop_row::agent_color` is not identical (`usize`): keep |
| Clock formatters: `agents/editable_step_plan.rs:153`, `agents/mid_run_note_panel.rs:135`, `agents/exchange_diagram.rs:123`, `components/research_run_board.rs:75`, `components/live_voice_call_card/model.rs:309`, `screens/agent_run_timeline.rs:111`, `screens/agent_action_log.rs:161`, `screens/team_run_waterfall.rs:298`, `components/pending_decision_stack.rs:186`, `components/case_plan_board.rs:219`, `components/task_relay_playback.rs:371` | 49 | medium | h:mm:ss, m:ss or HH:MM written again | bodies equal `clock_secs`, `day_clock` or `single_run_status_card::format_mm_ss`; `pub` names stay as one-line wrappers |
| `plural` copies: `agents/baton_pass_log.rs:292`, `agents/step_loop_row.rs:281` (+ `tool_call_network.rs:370`, `sub_run_tree.rs:188`), `components/data_flow_risk_map/rules.rs:5`, `screens/agent_task_list.rs:180`, `screens/agent_task_board.rs:328`, `screens/assistant_chat_progress_panel.rs:141`, `components/job_transit_bar.rs:130` | 43 | medium | singular/plural `format!` | same output as `internal::text::plural` |
| `civil_from_days` (Hinnant): `components/agent_context_map.rs:390`, `components/quota_usage_panel.rs:140`, `screens/agent_task_list.rs:194`, `components/change_log_timeline.rs:203`, `agents/overnight_run_digest.rs:310` | 62 | low | days to civil date, 5 kit copies | `rv2_affect::date_picker::Day::from_ordinal` (date_picker.rs:134) is `pub` and already a kit dependency |
| Short-month tables: `screens/agent_task_list.rs:191`, `screens/model_usage_analytics/figures.rs:17`, `components/quota_usage_panel.rs:30`, `components/agent_context_map.rs:379`, `components/period_picker.rs:23` | 15 | low | `["Jan", …, "Dec"]` x5 | one const in `internal` |
| Finite / non-negative clamps: `components/deliberation_digest.rs:174`, `per_run_token_ceiling.rs:87`, `quota_load_scheduler.rs:92`, `run_time_window.rs:40`, `schedule_variance_timeline.rs:65`, `task_assignment_board.rs:55`, `task_relay_playback.rs:168` (pub), `agents/run_call_flame_graph/model.rs:166`, `motion/tidal_wash_backdrop.rs:156` | 46 | medium | `if v.is_finite() && v > 0.0 { v } else { 0.0 }` | same as `series_trend_chart::non_negative` / `finite_or_zero` |
| NaN-to-0 unit clamp: `illustrations/voice_assistant_orb.rs:61`, `progress_pill_scene.rs:42`, `motion/folded_warm_backdrop.rs:116`, `motion/tidal_wash_backdrop.rs:148` | 18 | medium | `clamp_level` = `clamp_progress` = `clamp_unit` = `unit` | 4 identical; `job_transit_bar` and `live_voice_call_card` map inf differently, keep |
| `move_index` and renamed copies: `screens/agent_action_log.rs:241`, `agent_memory_manager.rs:171`, `agent_run_timeline.rs:157`, `agent_task_board.rs:306` (`step_index`), `agent_tool_explorer.rs:234` (`move_card`) | 55 | medium | identical 12-line clamp | one helper, other names `pub use` |
| Inline j/k clamps: `screens/agent_schedule_board.rs:309`, `agent_skill_library.rs:361`, `agent_task_list.rs:423` | 12 | medium | j/k clamp inline | differs from `move_index` on `k` with no selection: merging changes behaviour, owner call |
| Keyboard index helpers: `components/connector_picker.rs:15` = `quick_action_palette.rs:108` (= `multi_select_lookup::step_active`); `change_replay.rs:53` and `policy_gate_funnel.rs:269` re-implement `series_trend_chart` `IndexMove`/`step_index`; `policy_gate_funnel.rs:290` = `wrap_index`; `background_jobs_popover.rs:81` NavKey + `next_index` vs `exchange_diagram.rs:116`; `agents/work_item_rotator.rs:203`; `illustrations/inspected_agent_card_scene.rs:73` `next_step` x3 | 81 | medium | the same Home/End/Prev/Next table | `pub` and tested: retarget tests. `background_jobs_popover` clamps a stale index differently |
| Relative time: `screens/agent_task_list.rs:170` = `agent_memory_manager::ago_text`; `components/agent_context_map.rs:368` = `reversible_change_log::relative_time`; `agents/parallel_probe_feed.rs:162` near `format_ago` | 20 | medium | "just now / m / h / d ago" | probe feed changes "0s ago" to "now" (its own doc wants "now") |
| `screens/revenue_overview.rs:116` `sparkline_points` = `prompt_volume_explorer.rs:269` `trend_points` | 26 | medium | token-for-token copy | both `pub`, tests import each name |
| `screens/multi_agent_run_canvas.rs:288` zoom fns = `delegated_run_chat/logic.rs:284` | 8 | medium | same `zoom_step`, `fit_zoom` | `pub use` plus a 1-arg wrapper |
| Number words: `screens/chat_built_workflow_studio/model.rs:285` = `settings_members_teams.rs:163` | 6 | medium | same 0..=10 table | `u32` vs `usize`; wrappers stay |
| Misc single copies: `agents/co_editing_presence.rs:232` `format_spend` = `delegation_card_tree.rs:226` (9, medium); `agents/background_task_inbox.rs:264` toggle = `baton_pass_log.rs:320` (7); `agents/sub_run_tree.rs:246` toggle x3 (8); `screens/settings_members_teams.rs:790` toggle-in-Vec x3 (8); `agents/agent_folder_browser/helpers.rs:230` slug vs `item_dom` and `overnight_run_digest.rs:334` (6); `agents/run_call_flame_graph.rs:55` FNV-1a = `prompt_volume_explorer.rs:400` (3); `agents/ownership_escalation_chart/model.rs:509` and `run_state_diagram/model.rs:310` colour whitelist (8, medium, sanitizer); `agents/single_agent_stage.rs:187` split-at-max (4); `components/run_time_window.rs` + `grounded_field_extraction_map.rs:388` + `guarded_decision_flow.rs:402` `prefers_motion` = `internal::motion_allowed` (12); `screens/model_usage_analytics/figures.rs` text helpers; `illustrations/integration_arc_flow.rs:44` `word` = `as_str` (6); `illustrations/inspected_composer_scene.rs:45` row math (6); `screens/team_run_waterfall.rs:36` `WidthRange` and resize math vs `workspace_frame_inset/model.rs:26` (25, medium); `screens/settings_personal_preferences.rs:108` = `settings_profile::clip_to_limit` (2, medium); `screens/step_item_review.rs:128` `bar_percent` (3) | 125 | low-medium | small helpers written twice | each prover-checked as same output |

#### rv2-affect browser glue and illustrations

| Sites | Lines | Risk | What | Why removable (prover) |
|---|---:|---|---|---|
| `crates/rv2-affect/src/illustrations/glow_cloud.rs:16-150` | 125 | low | `SCRIPT`, `PUFFS`, `EYE_*`, `puffs()` byte-identical to `frost_cloud.rs:17-167` | `__P__` placeholder already parametrises the prefix; make frost items `pub(crate)` |
| `color_picker.rs:978-1034`, `date_picker.rs:594-666` | 27 | medium | re-implement `popover::listen`, `listen_js`, `release_js` | `Edges`/`Extent`/`place_card` differ and stay. Lower the kit-eval ratchet lines or `xtask ci` fails |
| `email_draft.rs:337` (+ `comment_thread.rs:171`, `message_actions.rs:210`, `filter_menu.rs:19`) | 14 | medium | height-glide ResizeObserver script x4 | host the helper in a ratchet-listed file, not `dom.rs` |
| `comment_thread.rs:105`, `tool_call_card.rs:258` (+ `thinking_loader.rs:324`, `tree_view.rs:521`) | 19 | low | `eval("return Date.now();")` x4 | one `dom::now_ms()` with `js_sys::Date::now()`, no eval; lower 3 ratchet lines |
| `dialog.rs:319` (+ `:264`, `dropdown_menu.rs:170`) | 10 | medium | controlled/uncontrolled `set_open` + trigger span copied | one hook in affect; kit sites are out of scope |
| `dropdown_menu.rs:185` vs `context_menu.rs:182` | 8 | medium | FocusBack match | shared fn in a ratchet-listed file |
| `context_menu.rs:221` | 5 | medium | extra eval for `rtl` that `page_layout` already returns | lower ratchet 5 to 4 |
| `switch.rs:85` (+ `text_field.rs:199`, `text_area.rs:184`, `icon_button`, `number_input`, `checkbox`, `resizable`, `color_picker`, `button`) | 15 | medium | `if let Some(h) = &onX { h.call(e) }` x5 per file | `dom::forward(h)`; SSR tests do not fire events, browser check |
| `illustrations/integration_beam.rs:256` (symbol parser = `agent_team.rs:111`), `:19` (PETAL = `integration_grid.rs:18`), `lead_sourcing.rs:168` (ChatGPT path = `model_wheel.rs:171`, ~2.7 KB), `layer_stack.rs:118` (motion probe = `lead_sourcing.rs:31`), `agent_team.rs:57`, `cover_flow.rs:289` | 27 | low | sprite, path and probe copies | pure fns and consts |
| `message_actions.rs:686` (send closure x2), `:58` (`unique_actions` = `reaction_bar.rs:73`, medium), `filter_menu.rs:240` (Enter = Space arm) | 24 | low-medium | copied handlers | local, compile catches |
| `time_picker.rs:821` ChevronIcon = `date_picker.rs:1165` | 15 | low | same SVG | `pub(crate)` icon |
| `crates/rv2-a2ui/src/catalog.rs:745` | 10 | medium | `stats()` re-implements `Reader::text` and `choice` | keep agent-facing error wording |

#### rv2-kit rsx and handler copies

| Sites | Lines | Risk | What | Why removable (prover) |
|---|---:|---|---|---|
| `screens/workspace_frame_inset.rs:561-766` | 90 | low | `ChatRowView` prop block (8 closures) pasted for pinned/project/recent | one row fn; signals and handlers are `Copy` |
| `blocks/metric_overview_board.rs:346` (+ `plan_comparison_section.rs:227`, `sales_metrics_panel.rs:286`, `single_agent_dashboard/cards.rs:14`) | 60 | medium | roll-to-value effect x4, `ROLL_FRAME_MS` x4 | generic `use_roll`; runtime animation |
| `agents/agent_clash_map.rs:867-1021` | 45 | medium | left/right chip blocks identical bar `data-side` | `chip_button` helper; keep DOM order; browser check |
| `illustrations/inspected_composer_scene.rs:81-250` | 45 | medium | copy of the card scene state machine | `use_inspect_scene(rest_step, row_count, selector)` |
| `components/spend_flow_diagram.rs:328-567` | 40 | medium | three card loops repeat prelude + 6 handlers | rsx refactor, browser check |
| `agents/co_editing_presence.rs:640-711` | 30 | low | Removed/Inserted arms differ by class | or-pattern + `matches!` |
| `components/parallel_work_grid.rs:136-168` | 30 | medium | `StateFilter` mirrors `ItemState` | `Option<ItemState>`; `pub` |
| `components/run_cost_breakdown.rs:602` vs `run_timing_waterfall.rs:524` | 22 | medium | roving tree keyboard handler | generic row helper |
| `agents/run_process_lanes.rs:1171` (+ `:1106`) | 27 | medium | box/shape buttons and who-block | conditional class; browser check |
| `screens/assistant_chat_sidebars.rs:752`, `chat_built_workflow_studio.rs:936`, `decision_queue.rs:201`, `issue_board_screen.rs:976`, `run_time_window.rs:513`, `source_linked_answer.rs:299`, `call_log_waterfall.rs:537`, `work_queue_flow.rs:195` (key tables), `decision_review_queue.rs:744`, `settings_members_teams.rs:442`, `tool_call_network.rs:563` | 189 | low-medium | copied buttons, arms and handlers | each loopable or one helper; `tool_call_network` merge also fixes bug at :582 |
| Remaining rv2-kit single-site handler and render copies (about 95 rows: `access_grant_prompt.rs:386`, `agent_fleet_overview.rs:218,350`, `agent_timeline_overview.rs:182`, `client_workspace.rs:477`, `agent_team_session.rs:510`, `invoice_credit_pair.rs:116,422`, `chart_answer_chat.rs:437`, `absence_digest.rs:376`, `annotation_sidebar.rs:278`, `automation_flow_editor.rs:483,526`, `connector_picker.rs:256`, `decision_review_queue.rs:262`, `deliberation_digest.rs:368`, `expandable_work_item_card.rs:117`, `charge_phase_builder.rs:663`, `file_drop_area.rs:346`, `inter_agent_message_feed.rs:441`, `model_failover_flow.rs:253`, `pending_decision_stack.rs:412`, `policy_rule_table.rs:979`, `run_control_composer.rs:331`, `run_cost_breakdown.rs:651`, `run_timing_waterfall.rs:573`, `schedule_variance_timeline.rs:334`, `segmented_bar_explorer.rs:473`, `sheet_grid.rs:454`, `session_packing_planner.rs:274,803`, `series_trend_chart.rs:243`, `task_assignment_board.rs:83`, `traffic_split_router.rs:186`, `workspace_territory_map.rs:457`, `glow_floor_backdrop.rs:183`, `internal.rs:392,645`, `baton_pass_log.rs:184,254`, `background_task_inbox.rs:344`, `request_routing_map.rs:278`, `reversible_change_log.rs:193`, `step_progress_list.rs:284`, `step_loop_row.rs:300`, `tool_call_network.rs:306,835`, `transit_route_map/render.rs:185,428`, and the screens `agent_roster.rs:539`, `agent_schedule_board.rs:71,361`, `agent_skill_library.rs:788`, `agent_spend_overview.rs:670`, `agent_task_board.rs:831`, `agent_tool_explorer.rs:348`, `ai_spend_chat_planner.rs:257` (x5 sites), `assistant_persona_step.rs:231`, `assistant_ready_step.rs:171`, `assistant_naming_step.rs:207`, `assistant_start_page.rs:144`, `automation_canvas.rs:1019,1125,1285`, `chat_built_workflow_studio/model.rs:663`, `delegated_run_chat/parts.rs:213,235`, `model_usage_analytics.rs:479`, `issue_board_screen.rs:19,1049`, `knowledge_source_step.rs:560`, `orchestrator_thread.rs:801`, `prompt_test_board.rs:494,685,838`, `prompt_volume_explorer.rs:718`, `settings_billing.rs:398`, `workspace_frame_inset.rs:445,491,905`, `team_run_waterfall.rs:474`, `settings_workspace_general.rs:67,78`, `settings_model_access.rs:205,549`, `settings_members_teams.rs:226`, `settings_privacy_controls.rs:171`) | 640 | low-medium | small copies of 2-30 lines each | prover note per row in the reader output; medium where a `pub` fn, an eval ratchet line or keyboard/focus behaviour moves |

#### rv2-gallery demos

| Sites | Lines | Risk | What | Why removable (prover) |
|---|---:|---|---|---|
| `kit/agents/run_checkpoint_rail.rs:29-153` | 24 | low | seeds and closures copied | gallery only |
| `kit/screens/prompt_volume_explorer.rs:9`, `model_usage_analytics.rs:172` | 32 | low | local Mode enum + buttons = `screens::Mode`/`ModePick` | visible label changes from "Sample data" to "Data" |
| `kit/blocks/agent_fleet_overview.rs:107` (+ `agent_timeline_overview.rs:149,179`) | 14 | low | InboxAction pairs x4 | ordered-slice helper |
| `kit/agents/reversible_change_log.rs:79`, `step_loop_row.rs:19`, `components/interruptible_answer_stream.rs:59`, `screens/agent_memory_manager.rs:36`, `motion/tidal_wash_backdrop.rs:19`, `screens/team_run_waterfall.rs:210`, `screens/delegated_run_chat.rs:38`, `screens/orchestrator_thread.rs:28`, `blocks/single_agent_dashboard.rs:8`, `affect/primitives.rs:26` | 68 | low | copied literals and closures | gallery-local |
| `kit/components/job_transit_bar.rs:31` | 3 | medium | `cfg!(wasm32)` guard re-implements `crate::tick` | convert to `if !crate::tick(..).await { break; }`; deleting the guard alone spins SSR |

#### Tests: helpers and fixtures

| Sites | Lines | Risk | What | Why removable (prover) |
|---|---:|---|---|---|
| `fn render` copies of `common::render`: `crates/rv2-kit/tests/components/main.rs:234-1476` (10 mods), `components/agent_context_map_graphs.rs:322`, `read_only.rs:283`, `motion/folded_warm_backdrop.rs:8`, `crates/rv2-ui/tests/catalogue.rs:12` | 54 | low | byte-identical SSR render helper | `use crate::common::render` |
| CSS rule extractors: `tests/blocks/main.rs:30`, `illustrations/main.rs:23`, `motion/main.rs:17`, `screens/automation_canvas.rs:13`, `agents/co_editing_presence.rs:731` (+ `components/ranking_bracket.rs:21`), inline at `blocks/run_tree_inspector.rs:120`, `components/assistant_memory_manager.rs:65`, `agents/worker_fleet_panel_worker_fleet_panel.rs:311`, `components/interruptible_answer_stream.rs:207`, `illustrations/keyboard_prompt_input.rs:158` | 66 | low | three semantics, many copies | move one of each into `common/mod.rs` under distinct names. Do not swap in `rule_body`: it matches the first occurrence and normalises whitespace |
| `rule()`/`css_block()` copies: `tests/screens/issue_board_screen.rs:10`, `settings_model_access.rs:14`, `settings_workspace_security.rs:10`, `workspace_chat.rs:54` | 37 | low | copies of `file_library.rs:12` `rule()` | exact-match helper in common |
| `count` copies: `tests/screens/chat_built_workflow_studio.rs:15`, `run_handoff_review.rs:228`; `screens/main.rs:72` `domains` = `names` | 9 | low | same body as `common::count` | |
| Fixture copies, agents: `run_process_lanes.rs:189` (66), `single_agent_stage.rs:86,11` (83), `request_routing_map.rs:521` (18), `agent_clash_map_clean_room_additions.rs:62` (18), `exchange_diagram_agents_amendment_two.rs:92,9` (24), `co_editing_presence.rs:221` (16), `baton_pass_log.rs:197` (12), `parallel_span_timeline.rs:133` (10), `tool_call_network.rs:129` (22), `transit_route_map.rs:132` passthrough | 269 | low | literals that bypass the file's own builders | helpers exist in the same file |
| Fixture copies, blocks: `integration_catalog.rs:105` (16), `invoice_credit_pair.rs:63` (22), `sales_metrics_panel.rs:68` (9), `run_tree_inspector.rs:199` (18), `plan_comparison_section.rs:124` (8), `expandable_panel_strip.rs:47` (5), `kanban_task_board.rs:133` (3), `agent_fleet_overview.rs:83` (1) | 82 | low | builders and app fns written twice | |
| Fixture copies, components: `branch_choice_map.rs:128` (16), `candidate_race_board.rs:141` (4), `model_selector.rs:164` (18), `pending_decision_stack.rs:9` (18), `deliberation_digest.rs:177` (10), `expandable_work_item_card.rs:8` (7), `period_picker.rs:40` (8), `file_drop_area.rs:93` (8), `metric_trend_card.rs:11` (2), `run_cost_breakdown.rs:9` (18), `schedule_variance_timeline.rs:11` (8), `task_assignment_board_timelines.rs:52` (12), `token_readiness_net.rs:133` (10), `spend_flow_diagram.rs:78` (5), `source_linked_answer.rs:182` (20), `series_trend_chart_amendment.rs:249` (12), `series_trend_chart.rs:240` (4), `session_packing_planner.rs:200` (12), `assistant_memory_manager.rs:76` (8) | 200 | low | | |
| Fixture copies, illustrations and motion: `keyboard_prompt_input.rs:90`, `frosted_folder_mark.rs:28`, `integration_arc_flow.rs:43`, `outreach_fanout_lines.rs:26`, `motion/flowing_gradient_text.rs:16` | 27 | low | identical app fns | |
| Fixture copies, screens: `agent_skill_library_amendment6_agent_skill_library.rs:7` (75, medium: fixtures differ, needs parameters), `automation_canvas.rs:247,835` (53), `agent_spend_overview_amendment6_agent_spend_overview.rs:8` (20), `agent_tool_explorer.rs:7` (1), `autonomy_settings.rs:387` (12), `autonomous_run_workspace.rs:33` (8), `ai_workspace_home.rs:76` (4), `assistant_naming_step.rs:142` (1), `connected_apps_catalogue.rs:198,378` (33), `company_register.rs:172` (20), `file_library.rs:148` (20), `orchestrator_thread.rs:287` (8), `revenue_chat_analyst.rs:203` (5) | 260 | low | the `amendmentN`, `screens_a` and `screens_agents_b` files are lane residue; merging them is the round-2 R1 item | |
| `tests/internal_helpers.rs:29`, `tooling/xtask/tests/release_profile.rs:53`, `kit_reach.rs:13`, `protection.rs:4`, `walk.rs:7`, `apps/api/tests/google_sign_in.rs:861,200`, `apps/api/src/presentation/handlers/openapi.rs:289` | 70 | low | duplicate tests and fixture scaffolding | xtask test files belong to the tests lane |
| `crates/rv2-kit/tests/agents/workspace_setup_checklist.rs:437` (src `workspace_setup_checklist.rs:459`) | 6 | medium | invite merge loop in two handlers | runtime path |

#### Server, client and tooling

| Sites | Lines | Risk | What | Why removable (prover) |
|---|---:|---|---|---|
| `crates/rv2-allsource/tests/core_contract.rs:579` | 3 | medium | hand-copied wire-type list that already drifted | use `DomainEvent::ALL_WIRE_TYPES`; fixes the B4 bug; live-only test |
| `crates/rv2-client/src/lib.rs:292` | 7 | low | `send_jsonl` copies `send` | `checked_text` helper |
| `crates/rv2-shared/src/config.rs:219` | 2 | **high** | blank-env filter spelled four ways | unifying changes boot behaviour (fixes the Google trim bug). Auth: waits for owner |
| `apps/web/src/dom.rs:41`, `apps/web/src/library/sidebar.rs:32` | 8 | medium | clipboard and focus helpers copied | needs a direct `rv2-affect` dependency in `apps/web` |
| `crates/rv2-ui/src/affiliate.rs:22`, `product_shell.rs:118`, `form.rs:142` | 23 | low | URL check, NavLink anchor x3, field triplet x3 | private, SSR output unchanged |
| `tooling/xtask/src/cloudflare.rs:61` (dx args = `collection.rs:106`), `kit_colours.rs:15,192`, `kit_prefixes.rs:51,124`, `release_html.rs:147`, `cloudflare_receipt.rs:76,148` (medium), `discovery.rs:112` (medium), `discovery.rs:407`, `cloudflare.rs:225`, `kit_eval.rs:40`, `main.rs:77`, `gates.rs:37`, `live.rs:27`, `collection_art.rs:62`, `styles.rs:89`, `dockerfile.rs:3` | 96 | low-medium | copies inside xtask | `discovery.rs:407` swap to chrono fixes the sitemap bug; release-gate paths are medium |
| `tooling/isa/src/main.rs:99,152`, `isa.rs:156` (medium: symlink semantics differ) | 14 | low-medium | `first_line`, catalog listing, dir walker | kit-index output may shift |

### dead-code (49 findings, 331 lines)

| file:start-end | Lines | Risk | What | Why removable (prover) |
|---|---:|---|---|---|
| `crates/rv2-kit/src/components/agent_context_map.rs:110-156` | 47 | medium | `tree_positions` test-only | `cause_analysis_tree` has its own; reword module doc :3-4 |
| `crates/rv2-kit/src/components/agent_context_map.rs:80-108` | 29 | medium | `side_slots`, `arc_positions` test-only | doc claims ring diagrams reuse them; none do |
| `crates/rv2-kit/src/components/agent_context_map.rs:404-416`, `:25-28` | 17 | low | `list_step`, `RING_W/H` with zero callers | |
| `crates/rv2-kit/src/blocks/agent_timeline_overview.rs:136-152` | 17 | medium | `since_last_seen` superseded by `event_tallies` | drop with its test assert |
| `crates/rv2-kit/src/screens/agent_skill_library.rs:240-256` | 17 | medium | `cycle_category` test-only; doc says wrapping, code clamps | |
| `crates/rv2-kit/src/agents/sub_run_tree.rs:161-175` | 15 | medium | `visible_keys` test-only | |
| `crates/rv2-affect/src/motion/number_ticker.rs:77-91` | 15 | medium | Rust mirror of the JS roll math | tests stay green if the JS breaks |
| `crates/rv2-kit/src/components/context_fill_grid.rs:230-324` | 14 | low | 4 tuple fields discarded as `_` | footer recomputes them |
| `crates/rv2-affect/src/blocks/testimonial_wall.rs:270-280`, `:413-424` | 13 | medium | `fit_columns` mirror of JS breakpoints; `data-items` written, never read | doc :16-17 describes nonexistent behaviour |
| `crates/rv2-kit/src/components/session_packing_planner.rs:262-272` | 11 | medium | `split_usage` test-only, component uses `fit()` | test proves nothing about the component |
| `crates/rv2-kit/src/agents/request_routing_map.rs:215-223` | 9 | medium | `flow_for` test-only | |
| `crates/rv2-kit/src/components/run_control_composer.rs:92-99` | 8 | medium | `enter_action` test-only; handler re-derives it | |
| `crates/rv2-kit/src/screens/agent_tool_explorer.rs:214-221`, `:933-935` | 11 | medium | `access_from_label` test-only; hidden input outside any form | |
| `crates/rv2-kit/src/screens/knowledge_source_step.rs:51-58` | 8 | medium | `next_status` test-only | |
| `crates/rv2-kit/tests/components/fill_in_prompt_templates.rs:60-67` and `let _ = Variant;` no-ops in `tests/components/{charge_phase_builder:292,connector_picker:146,connector_settings_card:49,file_drop_area:17}`, `tests/screens/{agent_task_list:188,agent_roster:22,agent_memory_manager:197,agent_schedule_board:173,assistant_start_page:19}`, `tests/agents/reversible_change_log.rs:145` | 19 | low | built and dropped, assert nothing | |
| `crates/rv2-kit/src/agents/mid_run_note_panel.rs:127-133` | 7 | medium | `advance` test-only | |
| `crates/rv2-affect/src/dialog.rs:128-200` | 7 | low | private `busy` prop never set; signal, effect and `aria-busy` dead | round 2 removed the CSS side only |
| `crates/rv2-affect/src/profile_menu.rs:287-292`, `illustrations/model_wheel.rs:237-240` | 11 | medium | `language_icon`, `row_opacity` zero callers | check kit-index before deleting |
| `crates/rv2-kit/src/screens/step_item_review.rs:135-141` | 6 | medium | `step_status_word` zero callers | or call it at :641 |
| `crates/rv2-kit/src/motion/blur_swap_container.rs:43-47` | 5 | medium | `motion_allowed` mirror of JS | |
| `crates/rv2-kit/src/components/agent_question_card.rs:114-117`, `period_picker.rs:75-78` | 8 | low-medium | zero-caller `pub` fns; `format_iso` doc wrong | |
| Unread fields and props: `agents/editable_step_plan.rs:411`, `step_progress_list.rs:212`, `work_queue_flow.rs:229`, `tool_call_network.rs:427`, `single_run_status_card.rs:373`, `reversible_change_log.rs:83`, `segmented_bar_explorer.rs:281`, `decision_review_queue.rs:474`, `screens/ai_spend_chat_planner.rs:333`, `automation_canvas.rs:374` | 24 | low | never read or never rendered | private |
| Gallery: `kit/agents/reversible_change_log.rs:7-9`, `ownership_escalation_chart.rs:47`, `components/branch_choice_map.rs:98-107`, `blocks/kanban_task_board.rs:224`, `components/workspace_territory_map.rs:9-85` | 9 | low | inert `allow`, no-op handlers, never-set signals | `branch_choice_map` `last` is a bug: wire `on_select` |
| `crates/rv2-affect/src/color_picker.rs:945-959`, `crates/rv2-ai/src/lib.rs:57,111` | 4 | low | unused key arms; `#[serde(default)]` on Serialize-only structs | |

### boilerplate-bloat (50 findings, 220 lines)

| file:start-end | Lines | Risk | What | Why removable (prover) |
|---|---:|---|---|---|
| `apps/api/Cargo.toml:8-9` and 12 other manifests | 24 | low | same `publish = false` comment x13 | `publish.workspace = true` |
| `crates/rv2-gallery/src/kit/components/spend_flow_diagram.rs:22-90` | 25 | low | six `FlowSource` literals | `source()` helper like `app()` |
| Test re-imports and aliases: `tests/screens/assistant_chat_sidebars.rs:4` (+ 6 files), `tests/blocks/{client_workspace:9,metric_overview_board:82,agent_timeline_overview:64}`, `tests/components/{background_jobs_popover:25,sheet_grid:34,working_trail_panel:84}`, `tests/screens/workspace_chat.rs:12` | 33 | low | names imported twice or under an alias | compile catches |
| `crates/rv2-kit/src/screens/model_usage_analytics.rs:159-186` | 14 | low | five `if figures {…} else {dash}` | `or_dash` closure |
| `crates/rv2-kit/src/screens/agent_action_log.rs:222-239` | 13 | low | three spelled-out filter chains | `StepFilter::all().map(…)` |
| `crates/rv2-gallery/src/kit/agents/run_state_diagram.rs:66-161` | 9 | low | `let mut x = x;` rebinding in every closure | |
| `crates/rv2-allsource/Cargo.toml:32-37`, `apps/api/Cargo.toml:74` | 7 | low | dev-deps repeating normal deps | |
| Clones and aliases of props: `components/consent_request_card.rs:200-320` (8), `quick_action_palette.rs:130` (7), `workspace_chat.rs:152` (6, medium, `pub`), `delegated_run_chat/parts.rs:79` (6), `agent_task_board.rs:521` (5), `invoice_credit_pair.rs:197` (5), `autonomy_settings.rs:183` (4), and 1-3 line items in `sub_run_tree.rs:308`, `step_progress_list.rs:243`, `work_queue_flow.rs:433`, `time_allocation_strip.rs:115`, `expandable_panel_strip.rs:110`, `agent_tool_reach_map.rs:11`, `ranking_bracket.rs:13`, `automation_flow_editor.rs:446`, `daily_tool_usage_field.rs:397`, `metric_tile.rs:188`, `fill_in_prompt_templates.rs:144`, `prompt_input_bar.rs:234`, `research_run_board.rs:683`, `run_time_window.rs:379`, `schedule_variance_timeline.rs:130`, `continent_highlight_map.rs:150`, `agent_task_list.rs:381`, `workspace_frame_inset.rs:983`, `workspace_chat.rs:266`, `workspace_setup_checklist.rs:223`, gallery `delegation_card_tree.rs:20`, `decision_review_queue.rs:51`, `delegated_run_chat.rs:176` | 89 | low | defensive clones of `Copy` values, renames, duplicated computations | |
| `crates/rv2-api-types/src/lib.rs:71-104`, `crates/rv2-ui/src/ad_gate.rs:46-58`, `Cargo.toml:239-242`, `crates/rv2-affect/src/illustrations/region_dach.rs:295`, `crates/rv2-affect/src/tooltip.rs:117-124` | 9 | low | redundant `#[serde(default)]` on `Option`; `Option<SlotState>`; restated release profile; duplicate bump | |

### tautological-test (21 findings, 197 lines)

| file:start-end | Lines | Risk | What | Why removable (prover) |
|---|---:|---|---|---|
| `crates/rv2-kit/tests/screens/multi_agent_run_canvas.rs:136-168` | 33 | medium | three tests assert fixture shape | no kit fn called; regenerate kit-index |
| `crates/rv2-kit/tests/screens/agent_run_timeline.rs:101-126` | 27 | medium | two fixture-only tests (+ :87-95) | |
| `crates/rv2-kit/tests/screens/agent_schedule_board.rs:92-122` | 22 | medium | recounts fixture run times | keep `marker_position` at :121 |
| `crates/rv2-kit/tests/screens/agent_skill_library.rs:138-148` | 14 | medium | counts disabled skills in its own fixture | |
| `crates/rv2-kit/tests/screens/agent_memory_manager.rs:143-151` | 10 | medium | filters fixture by flag | |
| `crates/rv2-kit/tests/screens/file_library.rs:86-110`, `settings_workspace_security.rs:195-212` | 29 | low | fixture asserts; struct round-trip | keep `SessionLength::parse("30d")` |
| `crates/rv2-kit/tests/components/schedule_variance_timeline.rs:196-204`, `segmented_bar_explorer.rs:73-79`, `prompt_input_bar.rs:14-21` | 24 | low | superseded smoke tests, own-field asserts | |
| `crates/rv2-kit/tests/read_only.rs:595-612`, `screens/agent_spend_overview_amendment6_agent_spend_overview.rs:97-101` | 14 | low | `[_;5].len() == [_;5].len()`; sum of a const | |
| `crates/rv2-affect/tests/{overlays.rs:637-641,visuals.rs:237-241}`, `rv2-analytics/src/lib.rs:283`, `rv2-ui/tests/consent_footer.rs:44-45`, `rv2-kit/tests/{agents/agent_clash_map.rs:217,components/agent_context_map_graphs.rs:235-238,screens/knowledge_source_step.rs:115-118,screens/orchestrator_thread.rs:161,screens/step_item_review.rs:207}` | 24 | low | `f(x) == f(x)`, derived `PartialEq`, `include_str!` non-empty, built-and-dropped | |

### passthrough-wrapper (34 findings, 114 lines)

| file:start-end | Lines | Risk | What | Why removable (prover) |
|---|---:|---|---|---|
| `crates/rv2-kit/src/screens/{settings_privacy_controls.rs:74,workspace_frame_inset/model.rs:160,revenue_chat_analyst.rs:104}`, `components/{context_folding_meter.rs:137,spend_flow_diagram/flow.rs:173}`, `blocks/chart_answer_chat.rs:212`, `crates/rv2-affect/src/{tooltip.rs:30,message_actions.rs:69}` | 29 | medium | `pub` wrappers over `==`, `>=`, `max(1)`, `unwrap_or`, `.default`, `compact_number` | tests assert std semantics; drop the test lines too |
| `crates/rv2-kit/src/agents/{run_process_lanes.rs:1332,tool_call_network.rs:149}`, `blocks/{kanban_task_board.rs:1248,expandable_panel_strip.rs:85,run_tree_inspector.rs:206}`, `components/{cause_analysis_tree.rs:252,data_flow_risk_map.rs:347,decision_review_queue.rs:216,connector_settings_card.rs:45,part_of_total_card.rs:298}`, `motion/blur_swap_container.rs:33`, `screens/{agent_tool_explorer.rs:223,model_usage_analytics/figures.rs:432,step_item_review.rs:270}` | 45 | low | one-caller forwards | |
| `crates/rv2-affect/src/{illustrations/integration_beam.rs:516,pagination.rs:305}`, gallery `kit/screens/{agent_skill_library.rs:7,step_item_review.rs:6}`, `kit/components/multi_select_lookup.rs:29` | 19 | low | forwards and dead branches in demo builders | `integration_beam` also clones the set per iteration |
| Tests: `rv2-kit/tests/{agents/step_loop_row.rs:11,components/case_plan_board.rs:83,agents/transit_route_map.rs:132,screens/revenue_overview.rs:133,screens/run_handoff_review.rs:184}` | 16 | low | test helpers that forward | |
| `apps/api/src/infrastructure/auth/oauth_routes.rs:317`, `tooling/xtask/src/process.rs:113` | 6 | low | one-caller forwards | oauth file is auth: waits for owner |

### impossible-case (29 findings, 97 lines)

| file:start-end | Lines | Risk | What | Why removable (prover) |
|---|---:|---|---|---|
| `crates/rv2-kit/src/agents/step_progress_list.rs:297-352` | 20 | low | re-find with an unreachable 12-line fallback | iterate items directly |
| `crates/rv2-kit/src/blocks/kanban_task_board.rs:210-213` (+ :826, :1065, :1235), `screens/agent_task_board.rs:495`, `components/policy_gate_funnel.rs:673`, `screens/run_handoff_review.rs:858` | 16 | low | guards inside branches that already exclude the case | |
| `crates/rv2-a2ui/src/surface.rs:154-165`, `:220-229` | 6 | low | cycle backstop the parent check excludes; `if let` after `existing()?` | |
| `crates/rv2-affect/src/{illustrations/logo_cluster.rs:69,segmented_control.rs:357,illustrations/region_dach.rs:60}` | 12 | low | fallbacks that can never fire | |
| `crates/rv2-kit/src/components/charge_phase_builder.rs:214-217` | 4 | medium | `period_end` always `Some`, kept alive by its test | |
| `Dockerfile:26-28` | 3 | medium | installs `ca-certificates` the slim image ships | not verified by an image build |
| Remaining: `baton_pass_log.rs:710`, `chart_answer_chat.rs:224`, `daily_usage_bars.rs:136`, `grounded_reply.rs:373`, `model_failover_flow.rs:180`, `agent_run_timeline.rs:436`, `delegated_run_chat/logic.rs:307`, `orchestrator_thread.rs:563`, `prompt_test_board.rs:223`, `step_item_review.rs:863`, `settings_personal_preferences.rs:138`, `settings_workspace_security.rs:125`, `tests/screens/settings_workspace_security.rs:124`, gallery `hourly_latency_band.rs:59`, `tooling/isa/src/isa.rs:91`, `tooling/xtask/src/{cloudflare.rs:250,styles.rs:79}` | 36 | low | | `daily_usage_bars` `max(0.0)` stays; only the alias goes |

### history-comment (18 findings, 44 lines)

| file:start-end | Lines | Risk | What | Why removable (prover) |
|---|---:|---|---|---|
| `crates/rv2-allsource/src/writer.rs:92-111`, `lib.rs:14-16`, `folders.rs:250` | 10 | low | 0.24.0 anecdotes, getformlab trivia | keep the builders-why and the SEAM pointer; :49-50 cites a stale SDK version |
| `tooling/xtask/src/{gates.rs:225-231,gates.rs:350-353,live.rs:16,main.rs:3-10}` | 8 | low | "used to", "this replaced"; `no_predecessor` doc now false (5 vendor exclusions at :261) | |
| `rustfmt.toml:3-14`, `Dockerfile:4-7` | 8 | low | rust-v1 provenance, "the repository had no container build" | keep the fork warning |
| `apps/api/src/presentation/handlers/posts.rs:71-96`, `apps/app/src/post_card.rs:3-7`, `apps/api/src/infrastructure/state.rs:35`, `apps/api/src/infrastructure/auth/middleware.rs:3-5` (+ `better.rs:8`) | 10 | low | "previously returned", "ported from" | auth files: waits for owner |
| `crates/rv2-kit/tests/screens/ai_workspace_home.rs:1` (+ 3 files), `crates/rv2-ui/src/product_shell.rs:12-15` | 6 | low | "Lane screens-a:", "There used to be three" | |

### speculative-generality (11 findings, 41 lines)

| file:start-end | Lines | Risk | What | Why removable (prover) |
|---|---:|---|---|---|
| `crates/rv2-kit/src/agents/parallel_span_timeline.rs:110-120`, `components/transient_notice_stack.rs:111-125`, `screens/decision_queue/model.rs:425-446` | 12 | medium | params and return values only tests use | `pub` signature change |
| Gallery `kit/screens/{agent_spend_overview.rs:7,agent_schedule_board.rs:36,agent_task_list.rs:9,autonomous_run_workspace.rs:69}` | 20 | low | params always the same value | |
| `crates/rv2-affect/src/select.rs:164`, `rv2-kit/src/screens/orchestrator_thread.rs:234`, `tooling/xtask/src/release_html.rs:72-113` | 9 | low | `show(None)`, `streaming: true`, closure always `String::new` | |

### other (15 findings, 28 lines)

| file:start-end | Lines | Risk | What | Why removable (prover) |
|---|---:|---|---|---|
| `crates/rv2-a2ui-dioxus/tests/render.rs:103-117` | 10 | low | timing loop never asserted, prints 128 lines of HTML | keep the determinism `assert_eq` |
| False docs: `crates/rv2-kit/src/components/inter_agent_message_feed.rs:12`, `transient_notice_stack.rs:9`, `screens/agent_tool_explorer.rs:21`, `screens/orchestrator_thread.rs:26`, `crates/rv2-ui/src/{site.rs:25,motion.rs:68}` | 8 | low | say "not implemented" for features that exist, or describe the wrong return | rewrite, not delete |
| Copied test module docs: `tests/agents/run_process_lanes.rs:1`, `agent_clash_map_clean_room_additions.rs:1`, `tests/components/context_fill_grid.rs:1` (+2); misnamed test `overnight_run_digest.rs:89`; repeat assert `baton_pass_log.rs:388` | 5 | low | | |
| `apps/api/src/lib.rs:54`, `Cargo.toml:70-72`, `crates/rv2-kit/src/screens/step_item_review.rs:910` | 5 | low | documents a non-added attribute; note compensating for stale ADR 001:125; LCS computed twice | fix ADR snippet, then drop the note |

### test-cannot-fail (5 findings, 19 lines)

| file:start-end | Lines | Risk | What | Why removable (prover) |
|---|---:|---|---|---|
| `crates/rv2-ui/src/primitives.rs:424-430` | 7 | low | asserts `format!("{:02}", 1u8)`, never renders `StepMarker` | render it, or delete |
| `crates/rv2-kit/tests/components/agent_context_map_graphs.rs:305-308` | 5 | low | builds and discards a struct to use an import | |
| `crates/rv2-kit/tests/internal_helpers.rs:36-40` | 5 | low | fn-pointer coercion; compile-time only | |
| `crates/rv2-kit/tests/blocks/single_agent_dashboard.rs:329`, `screens/chat_built_workflow_studio.rs:354-361` | 2 | low | `open > 0` always true; "in order" test without an order check | |

### masking-error-handling (1 finding, 13 lines)

| file:start-end | Lines | Risk | What | Why removable (prover) |
|---|---:|---|---|---|
| `crates/rv2-kit/src/agents/sub_run_tree.rs:195-234` | 13 | low | private `Summary` copies `TreeSummary` field by field to stringify spend | prover reclassed it as boilerplate; no error is hidden |

### restating-comment (3 findings, 6 lines)

| file:start-end | Lines | Risk | What | Why removable (prover) |
|---|---:|---|---|---|
| `apps/api/src/main.rs:16-20` | 2 | low | copies the `init_metrics` doc rationale | keep the ordering why |
| `crates/rv2-kit/src/screens/prompt_volume_explorer.rs:189`, `crates/rv2-ui/src/motion.rs:193,242,484` | 4 | low | "Rounds to one decimal place.", "// Mouth." | |

## Rejected (proved needed)

| file:line | Raised as | Why it stays |
|---|---|---|
| `apps/app/src/routes.rs:3` | wrong doc | wrong, not removable: fix it (listed as a bug) |
| `apps/api/src/infrastructure/observability.rs:186` | contradicting doc | "below" matches source order |
| `apps/api/src/infrastructure/auth/middleware.rs:176` | determinism test | catches random or stateful mapping; strengthen with a golden UUID |
| `crates/rv2-allsource/src/writer.rs:117` | SEAM essay | ADR convention puts SEAM notes at the site; review doc cites it |
| `crates/rv2-api-types/src/lib.rs:246` | round-trip with no golden | fails on `serde(skip)`/rename asymmetry; covers the wasm DTO crate alone |
| `crates/rv2-affect/tests/primitives.rs:429` | handler tests | pin fork-facing handler props; SSR with handlers can panic |
| `crates/rv2-jobs/src/lib.rs:315` | no-assert shutdown test | a panic or hang fails it |
| `crates/rv2-kit/src/blocks/invoice_credit_pair.rs:87,299`, `chart_answer_chat.rs:744`, `expandable_work_item_card.rs:31`, `provider_usage_chart.rs:95` | dead props, unwired controls | spec-mandated; unwired is a functional gap, not slop |
| `crates/rv2-kit/src/blocks/client_workspace.rs:186`, `illustrations/task_branch_scene.rs:105` | unused `pub use` | deliberate pub-surface keep (R5) |
| `crates/rv2-kit/src/components/access_grant_prompt.rs:158`, `job_transit_bar.rs:177` | duplicates | `pub` and tested; `agent_tone` is the canonical copy |
| `crates/rv2-kit/src/components/annotation_sidebar.rs:131`, `task_assignment_board.rs:157`, `screens/agent_task_board.rs:355`, `screens/agent_task_list.rs:352` | duplicates | outputs differ (weeks, wrap at 1440, `?` fallback kept by round 2) |
| `crates/rv2-kit/src/components/daily_tool_usage_field.rs:224`, `screens/settings_workspace_general.rs:133`, `screens/run_handoff_review.rs:412`, `tests/components/policy_rule_table.rs:163`, `tests/components/ranking_bracket.rs:21` | duplicates | merge saves no lines |
| `crates/rv2-kit/src/components/expandable_work_item_card.rs:412,446` | impossible case, duplicate | host can flip `read_only` with the menu open; peek avoids a stale list |
| `crates/rv2-kit/src/components/context_treemap.rs:20` | doc names a missing prop | spec'd capability, stated as a limitation |
| `crates/rv2-kit/src/motion/folded_warm_backdrop.rs:106` | three colour sanitizers | three policies; merging changes accepted input of a style filter |
| `crates/rv2-kit/src/screens/agent_roster.rs:7` | doc vs code | code is wrong (bug), doc stays |
| `crates/rv2-kit/src/screens/automation_canvas/model.rs:449` | wrappers | `pub` kit API with documented contracts |
| `crates/rv2-kit/src/screens/multi_agent_run_canvas.rs:521` | impossible fallback | it is the `Option` handling of `.find()`; no saving |
| `crates/rv2-kit/src/screens/settings_workspace_security.rs:308` | masking | read-only hosts need the no-handler path; copy fix only |
| `crates/rv2-kit/tests/agents/{sub_run_tree.rs:7,worker_fleet_panel.rs:9}`, `tests/components/{change_log_timeline.rs:46,task_assignment_board.rs:68}`, `tests/screens/company_register.rs:204` | duplicate fixtures | fixtures differ in values the asserts read |
| `crates/rv2-kit/tests/components/{research_run_board.rs:372,run_time_window.rs:419,task_relay_playback.rs:385}`, `tests/illustrations/agent_handover_scene.rs:20` | `f(x) == f(x)` | fails under a per-instance hasher; guards a stability contract |
| `crates/rv2-kit/tests/screens/issue_board_screen.rs:95` | fixture length | proves the columns drop no issue |
| `crates/rv2-kit/tests/internal_helpers.rs:14` | no-assert tests | guard the SSR no-panic contract |
| `crates/rv2-ui/src/{site.rs:5,lib.rs:52,form.rs:48,feedback.rs:11,primitives.rs:7,typography.rs:68}` | history comments | record the defect behind a rule (house style) |
| `crates/rv2-affect/tests/common/mod.rs:1` | cross-crate render copy | no shared dev-dependency crate |
| `tooling/xtask/tests/actions.rs:18` | asserts `ALLOWED` is empty | deliberate tripwire for the no-workflow decision |
| `tooling/isa/src/index.rs:517` | skips unreadable examples | forks dropping kit pages must not fail the index |
| `deploy/nginx.spa.conf:1` | two confs share 22 lines | fork-facing single-file templates; tests parse each |

## Suggested order

Low risk first, largest saving first. Each step is a separate change with
`cargo xtask ci` green.

1. **Test helpers and fixtures** (about 1,000 lines, low): `common::render`,
   one copy each of the three CSS extractors, `rule()`, `count`, and the
   fixture copies that bypass their own file's builders. Merge the
   `amendmentN`/`screens_a`/`screens_agents_b` files at the same time (round-2
   R1). Compile and the tests themselves catch mistakes.
2. **Byte-identical blocks** (about 230 lines, low): `glow_cloud` onto
   `frost_cloud` (125), the `ChatRowView` block in `workspace_frame_inset`
   (90), `civil_from_days` onto `Day::from_ordinal` (62).
3. **Private helper copies in rv2-kit** (about 250 lines, low): `class_list`,
   `initial_of` and its `?` twin, short-month tables, clamps that are
   private.
4. **Tests that cannot fail or only check fixtures** (216 lines, low then
   medium): delete or rewrite, then regenerate the kit index. Fix the four
   tests in [Tests that pass when they should not](#tests-that-pass-when-they-should-not)
   in the same change.
5. **Comments** (78 lines across history, restating and false docs, low).
6. **Private dead code, passthroughs, impossible cases, ceremony** (about 350
   lines, low).
7. **`pub` helper families** (about 650 lines, medium): thousands grouping
   (one `u64` helper, not `group_digits(usize)`), hash slots (must stay
   byte-identical), clock and plural helpers, `move_index`, the `IndexMove`
   copies. Keep every `pub` name as `pub use`; retarget the tests.
8. **Test-only `pub` functions** (about 200 lines, medium): delete with their
   tests, or make the component call them so the test covers shipped code.
9. **rsx and handler merges that change runtime behaviour** (medium, browser
   check each): `agent_clash_map` chips, `metric_overview_board` roll hook,
   `inspected_composer_scene`, `spend_flow_diagram`, rv2-affect popover and
   eval helpers (lower the kit-eval ratchet in the same change), the inline
   j/k clamps (behaviour change: owner call).
10. **Waits for owner** (auth, billing, member data):
    `crates/rv2-shared/src/config.rs:219` (the one high-risk group, and the
    Google trim bug), `apps/api/src/infrastructure/auth/oauth_routes.rs:317`,
    the auth history comments in `middleware.rs` and `better.rs`,
    `crates/rv2-kit/src/screens/settings_billing.rs:398`, and the
    `settings_members_teams.rs` and `settings_profile.rs` bugs (bulk role
    change, bulk remove without confirm, discarded email and password).

The 112 bugs are not ordered here; most are single-site fixes that can ride
with the step that touches the same file.
