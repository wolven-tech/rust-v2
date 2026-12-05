# Review discipline

| # | Control |
|---|---|
| 1 | **Delegation exclusion** applies only to a check that both fires *and* covers the path. Never to an unknown trigger, never to a partially-blind gate. |
| 2 | **Counter-refuters get the documented killer for the exact signal** that produced the finding, pre-loaded. |
| 3 | **Reproduce or drop.** A defect carries a command that was run with its output pasted, or a `file:line` quoted this session. An unproven suspicion routes to a human — the correct destination, not a bin. |
| 4 | **A kill needs evidence too.** An unevidenced kill does not kill. Without this symmetry kills are cheaper than findings and the panel under-reports. |
| 5 | **Deltas only, measured twice.** No stored counts. |
| 6 | **Direction lives in the command, not the brief.** A grep matching `[+-]` matches both directions identically; pair the tuples by key and compare, or the detector is a coin flip dressed as a check. |
| 7 | **Distrust prose, trust config.** Re-grep every cited symbol before a finding rests on it. A stale line number in a rule doc is doc drift, **never** a code finding. |
| 8 | **A gate's own warning is a lead, never a finding.** Verify against the tree; name which gate you distrusted. |
| 9 | **rock / sand / water.** Only `rock` is a defect. `sand` is a hand-check carrying a pass criterion. Never a number, never a duration. |
| 10 | **Sanctioned shapes carve out.** `Additive defaulted event fields, new wire variants and live-Core ignores (see AGENTS.md)` — the repo's own prescribed moves are findings only under a named extra condition. |
| 11 | **Environment is not a defect.** An unreachable service, a missing fetched asset, a cold build, a fresh checkout. **An unavailable tool is a connection failure, never evidence of absence.** |
| 12 | **A subagent's report is testimony.** Re-read every cited `file:line` at HEAD; a citation that does not say what the finding claims drops it, and **the drop is printed**. Cross-agent agreement gives **no** confidence boost. |
| 13 | **Self-consistency.** Ships no gate script and runs no build. A skill that detects unwired gates must not become one. A probe that earns permanence gets promoted to a real gate and wired in, in the same change. |
| 14 | **The orchestrator's own prose is testimony too.** Phase 5.5 reads it: a quantifier carries the command that establishes it, or is **rewritten to the bounded observation and the rewrite printed**. |
