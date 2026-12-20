---
name: prove-it
description: Independently review a rust-v2 feature, fix, guard or refactor against its actual claims, xtask gate coverage and end-to-end behavior. Return evidence and outstanding manual checks.
---

Review each promised result. Find a reachable input, state or call path where it fails. Work read-only. Use repository-relative paths and grep symbols again on the reviewed revision.

## Review phases

| Phase | Mechanical / judged | Agents |
|---|---|---|
| 0 — Frame: range, liveness, claims, hunk coverage | mechanical + one echo | 0 |
| 1 — Ledger + owned probes | fully mechanical | 0 |
| 2 — Refuters, gated by diff surface | judged | 1 per triggered lens |
| 3 — Counter-refutation, scaled by finding count | judged, evidence-bound | 0–2 |
| 4 — Manual routing | mechanical table join | 0 |
| 5 — Emit | mechanical | 0 |
| 5.5 — Self-audit of the assembled emission | fully mechanical | 0 |

Frame the explicit range, design and claim IDs. Otherwise resolve the trunk with `git symbolic-ref --short refs/remotes/origin/HEAD` (observed `origin/main`) and use the merge base. Inspect `git status --short --branch`, `git diff --name-status`, and PR state with `gh pr view` where applicable. Include staged, unstaged and untracked changes when reviewing a working tree. Report a detached head or missing PR without guessing liveness.

At base and head, compare each probe and report added or weakened behavior only. Map each hunk to a claim or list it as unclaimed. Use [coverage](references/coverage-ledger.md) to exclude proven checks. `cargo xtask collection` (run by hand, not part of `ci`) is the only Chrome coverage and covers only the A2UI collection. Recheck merge authority.

| Shape | Lenses | The thing to refute |
|---|---|---|
| `ships-behaviour` | all triggered | the behaviour never happens on some path |
| `fixes-defect` | guard, wiring, second-item | the invariant is unasserted, or a sibling call site still has the bug |
| `adds-guard` | guard, cosmetic | the guard is unwired, or its pattern matches nothing |
| `refactor-no-behaviour-change` | reuse, guard | the **absence** of behaviour change |
| `NOT A CLAIM` | none | "improves reliability" asserts nothing; say so rather than hunting it |

| Lens | Trigger |
|---|---|
| [Placement](references/placement-map.md) | New dependency, data contract, boundary or unit |
| [Reuse](references/patterns-index.md) | New file, symbol or responsibility |
| [Guard](references/guard-ratchets.md) | Scan, test, path, allowance, fixture or invocation changes |
| [Cosmetic](references/cosmetic-probes.md) | Every claim |
| [Wiring](references/wiring-and-second-item.md) | Registration, data or rendering chain |
| [Second item](references/wiring-and-second-item.md) | Any state decision, error arm, transition or iteration |

Use independent refuters with the relevant diff inlined if authorized and available. Otherwise keep separate sequential lens notes, in scratch files if allowed. State mode and skipped lenses with reasons. Challenge each candidate against its documented disproof. Use zero counter-refuters for no findings, one for up to two, two otherwise, subject to the same fallback. Join verdicts by ID mechanically. Apply [discipline](references/discipline.md), then [route manual checks](references/manual-verification-routes.md).

## Review output

| # | Block | Prints when |
|---|---|---|
| 0 | header | always |
| 1 | `CLAIMS` + `UNCLAIMED HUNKS` | always |
| 2 | `VERIFY BY HAND` | **always** — "0 items, no hand-check owed" is a real outcome |
| 3 | `FINDINGS` | when any survived |
| 4 | `ATTACKS TRIED` | always |
| 5 | `LEDGER` | always |
| 6 | `CONSIDERED AND DROPPED` | always |
| 7 | `NEXT` | when there is a finding worth tracking |
| 8 | `SELF-AUDIT` | always |

Header gives range, mode and CLAIMS HOLD, CLAIM REFUTED or UNPROVEN with outstanding count. Mark each claim HOLDS, REFUTED, UNVERIFIABLE HERE or NOT A CLAIM. Findings name consequence (BLOCKS-CLAIM, SILENT-RISK, WRONG-PLANE), triggering input, evidence and why the counterexample survives. Audit citations, command targets, counts and unresolved questions before replying. Keep the review local.
