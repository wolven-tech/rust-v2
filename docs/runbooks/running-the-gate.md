# Running the gate on a shared machine

`cargo xtask ci` is the whole gate ([CONTRIBUTING.md](../../CONTRIBUTING.md)).
On a machine where several sessions build at once, how it is invoked decides
whether it finishes. The numbers below come from the agent transcripts of
2026-11-26 to 2026-12-26
([audit](../reports/2026-12-26-compute-and-tool-call-audit.md)).

## One phase per command, each under its own timeout

```bash
timeout -k 15 300 cargo xtask ci lint
timeout -k 15 300 cargo xtask ci build
timeout -k 15 300 cargo xtask ci test
timeout -k 15 300 cargo xtask ci verify
```

- **Each phase fits 300 s; four in sequence do not.** A bare
  `timeout 300 cargo xtask ci` was killed at exit 124 26 times in the month
  above (9,849 s). A bare `ci` now stamps each phase that passes with the exact
  tree it passed on (`target/xtask-ci/`), and skips a stamped phase while the
  tree is unchanged, for up to six hours. Rerunning it under the same cap
  therefore moves forward a phase at a time. `cargo xtask ci --fresh` ignores
  the stamps; `cargo xtask ci <phase>` always runs that phase.
- **One build of your own at a time.** Two compiles from one session compete
  for the same cores and the same build directory.
- **Do not queue builds behind a machine-wide one-slot lock.** The `cos lock`
  build slot, used until 2026-12-26, held 13 builds from six repositories at
  once while load sat at 8 on 12 cores; queued time reached 3,953 s for one
  call.
- **When a phase times out, count compilers first** (`pgrep -x rustc | wc -l`)
  before blaming the change.

## Reading the result

Every phase prints two lines a log watcher can match:

```
xtask-ci: test starting, load 31.2 30.1 29.8 on 12 cores, 203.4 GiB free for the build directory
xtask-ci: test ok 212s
xtask-ci: lint fail 41s at step "rustfmt"; rerun only this phase: cargo xtask ci lint
```

- Wait on `xtask-ci: <phase> (ok|fail)` with a background task and its
  notification, or the Monitor tool. Foreground `until grep …; sleep` loops
  over a task's output file cost 31,877 s in that month.
- The `starting` line carries load, core count and free disk, so a slow phase
  needs no separate `uptime`, `pgrep -x rustc` or `df` probe.
- After a failure, fix the named step and rerun that phase, not the whole gate:
  54 same-phase reruns of a failed wide gate cost 9,906 s and 35 failed again.

## Free space

A phase refuses to start with under 10 GiB free on the build directory's
volume, naming `target-gc propose`. Running out mid-compile surfaced as a
corrupt `dep-graph.part.bin` minutes into an `rv2-affect` build.

## Fingerprints

Keep one target directory per worktree at a time on one set of flags:

- Do not set `CARGO_PROFILE_*` or `RUSTFLAGS` for one command against a
  shared target directory. Both feed every artifact's fingerprint, so the next
  ordinary command rebuilds what that one compiled.
- Run ad hoc clippy with the gate's flags:
  `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`.
  Without `--all-features` the feature set differs from the gate's, and the run re-checks the dependency
  graph instead of reusing it: measured on 2026-12-26, 57 units and 237 s,
  against 0 units and 1 s for a second run with the gate's flags.
- `cargo xtask ci build` and `ci test` share artifacts: a `cargo build
  --workspace` after `cargo test --workspace --no-run` compiled 0 units in 1 s.
- Seed a new worktree's `target/` from a warm one with `cp -Rc` (APFS clone)
  before its first gate.
