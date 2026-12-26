# Compute and tool-call audit

Where agent sessions on rust-v2 waited on CPU, RAM, disk and slow tool calls,
2026-11-26 to 2026-12-26, and what was changed about it. The runbook that
follows from it is [Running the gate](../runbooks/running-the-gate.md).

## Method

Every Claude Code transcript under
`~/.claude/projects/-Users-decebaldobrica-Projects-founder-mode-rust-v2*`
with activity in the window: 1,276 JSONL files (subagents included), 42
sessions, 20,073 tool calls. A call's duration is the gap between its
`tool_use` line and its `tool_result` line; a background call's is the gap to
its task notification. Four read-only miners (by tool, gates and lock,
resources, workflow patterns) produced the figures, and a fifth re-ran the
five largest. Figures marked *re-run* reproduced; the rest are single-query.

Limits: a background duration includes any queue wait and the delay until the
notification was delivered; command categories come from regular expressions
over the command text; the machine is shared with other repositories, whose
builds are counted only where they held a lock a rust-v2 call waited on.

## Where the time went

| Wait | Calls | Seconds | Source |
|---|---|---|---|
| Owner answering a question or a permission prompt | 98 | 282,395 | AskUserQuestion 72 calls 198,061 s *re-run*; Bash permission prompts 26 calls 84,334 s |
| `cos lock` build queue (one slot, machine-wide) | 170 | 86,687 | single-lock calls with no loop, lower bound *re-run* |
| Foreground polling (`sleep`, `until grep`, `hc wait --timeout`) | 392 | 31,877 | |
| Per-call shell start (Bash calls ≤10 s) | 11,329 | 27,326 | p50 2.1 s against Read p50 0.1 s; `zsh -l -i -c true` 4.83 s |
| `dx serve` / SSG build and readiness loops | 87 | 26,834 | inflated by long-lived servers |
| Bare `cargo xtask ci` killed at exit 124 | 26 | 9,849 | *re-run* |
| Same phase rerun after it failed | 54 | 9,906 | 35 failed again |
| `cargo test -p xtask` suites | 62 | 15,561 | `--test cloudflare` 10 runs 13,005 s, overlaps the lock queue |
| wasm32 checks run outside the gate | 52 | 5,315 | |
| `xtask live` and `xtask collection` | 22 | 5,594 | |
| Probes (`pgrep`, `df`, `ps`, `uptime`) | 239 | 1,662 | |

### The lock queue

`cos lock run` has one build slot shared by every repository on the machine.
Two rust-v2 calls on 2026-12-26 measured it directly: each was a command that
fails in under a second, and they spent 377 s and 434 s queued. Across the
month, of 133,064 s spent in 194 locked background build calls, at least
62,598 s (47%) was queue (calls over their 315 s maximum hold). The queue
reached 14 deep; 13 builds from six repositories waited at 16:56 while load
was 8.04 on 12 cores, so the slot, not the CPU, was the limit. The owner
stopped using it on 2026-12-26.

### CPU, RAM and disk

- Load: 1-minute load peaked at 381.72 (2026-12-03) and 255.87 (2026-12-24) on
  12 cores; `pgrep -x rustc` peaked at 19.
- RAM: no OOM kill and no swap event in the window.
- Disk: 869 of 1,139 session starts reported free space under target-gc's
  139 GiB floor, down to 3.0 GiB on 2026-12-01, with idle build directories
  holding up to 193.5 GiB. ENOSPC broke an `rv2-affect` compile twice on
  2026-12-01; the session then waited 3,949 s for the owner to approve
  `target-gc`.
- sccache (global `~/.cargo/config.toml`): Rust hit rate 18.92%, cache at its
  10 GiB maximum; "Failed to send data" errors in 25 results, which is why 37
  commands set `RUSTC_WRAPPER=` for one run.

### Gate fingerprints

Measured in one warm worktree on 2026-12-26, each command started only with
fewer than 6 `rustc` processes running:

| Command, in order | Units compiled or checked | Seconds |
|---|---|---|
| `cargo build --locked --workspace` (warm) | 0 | 1 |
| `cargo test --locked --workspace --no-run` (second attempt; the first ran out its 300 s at load 27–40 after 15 units) | 3 | 85 |
| `cargo build --locked --workspace` again | 0 | 1 |
| `cargo clippy --workspace --all-targets --all-features` (the gate's flags) | 9 | 283 |
| `cargo clippy --workspace --all-targets` (default features) | 57 | 237 |
| `cargo clippy --workspace --all-targets --all-features` again | 0 | 1 |

`ci build` and `ci test` do not invalidate each other. The clippy feature sets
are disjoint but both stay cached, so the gate itself pays once; the cost
lands on an ad hoc `cargo clippy -p <crate>` without `--all-features`, which
re-checks the graph (35 such holders were seen in the lock queue). Changing
the gate's clippy to default features would drop lint coverage of
`web/server` and `api/allsource-auth` code for no gate-time saving, so it was
not changed.

## What changed in this repository

See the pull request for the ranked tables. In short: `cargo xtask ci` with no
phase skips phases already green on the same tree (`tooling/xtask/src/ci_state.rs`),
every phase prints a `starting` line with load, cores and free disk and a
one-line `ok`/`fail` verdict naming the failed step and the narrow rerun, and a
phase refuses to start with under 10 GiB free.

## Not in this repository

| Finding | Owner |
|---|---|
| One-slot machine-wide build lock | owner (`cos`), now unused |
| Foreground `hc wait --timeout 290` and `until grep` loops | owner (hc-orchestrate skill) |
| 2.1 s per Bash call from the interactive zsh profile | owner (`~/.zshrc` guard on `$CLAUDECODE`) |
| sccache cache full at 10 GiB, 18.92% hit rate | owner (`~/.cargo/config.toml`) |
| Permission prompts on 26 recurring commands | owner (allow rules) |
| Idle build directories under `rust-v2-agents/*` | owner (target-gc auto-evict) |
| `cargo test -p xtask --test cloudflare` drives real builds | tests lane |
