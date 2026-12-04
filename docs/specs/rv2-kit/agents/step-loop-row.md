# Step Loop Row

Source item: affectUI Pro `components/agent-loop` (functional reference only; see README).

## Purpose
Shows one run of work that moves through a fixed sequence of steps, such as plan, build, verify, review and scan, and shows every time the run went back to an earlier step. A person can see at a glance where the run is, what each step did, how often and why it looped back, and what artifacts each step produced. Used for a single pipeline run in a coding or delivery agent.

## Data
| Field | Type | Meaning |
|---|---|---|
| `steps` | Step[] | Every step in order. Order is the sequence of the run. Required. |
| `loops` | Loop[] | Each time the run went back from a later step to an earlier one, or from a step to itself. Drawn beneath the row. Optional. |
| `artifacts` | Artifact[] | Things the run produced, each tied to one step. Shown beneath the row. Optional. |
| `title` | string | Header label. Default: "Agent loop". |
| `subtitle` | string | Quiet text beside the title, such as the branch or project name. Optional. |
| `root_logo` | node | Small mark placed before the subtitle, for example the repository's mark. Optional. |
| `iteration` | number | Shown in the header. Default: 1 plus the total count of all loops. |
| `format_duration` | (ms) => string | Formats step times. Default: seconds below one minute, then minutes and seconds with a leading zero on the seconds, such as "12s" and "2m 05s". |
| `on_select` | ({ step } \| { loop } \| { artifact } \| null) => void | Fires when a step's, a loop count's or an artifact's card opens, and with `null` when it closes. Optional. |
| `children` | node | Slot rendered beneath the artifacts. Optional. |
| `class_name` | string | Extra class on the root. Optional. |

Step:

| Field | Type | Meaning |
|---|---|---|
| `step_key` | string | Identity. Must be unique within the run. Loop references use it. |
| `label` | string | One word, such as "Plan", "Build", "QA". |
| `status` | "queued" \| "running" \| "done" \| "failed" | Lifecycle position. |
| `agent` | { `agent_key`?, `name`?, `color`? } | The agent doing the step. Its mark is derived from `agent_key`, defaulting to the step's key. Each step without a chosen color gets one from a quiet palette. |
| `model` | { `name`, `logo`? } | Model used by the step. Shown after the label. |
| `summary` | string | One short line describing what the step is doing or did. |
| `tokens` | number? | Tokens consumed by this step. |
| `elapsed_ms` | number? | Time spent. |
| `progress` | number? | 0 to 1, meaningful only while running. Absent while running means an indeterminate sweep. |
| `tools` | { `name`, `logo`? }[] | Tools the step works with. |

Loop:

| Field | Type | Meaning |
|---|---|---|
| `loop_key` | string? | Identity. Generated from the endpoints when absent. |
| `from_step` | string | Step key where the return originated. |
| `to_step` | string | Step key the run returned to. Must be at or before `from_step`. |
| `count` | number | How many times this return happened. Zero means the path is possible but has not fired. |
| `label` | string? | Short name of the route, such as "checks failed". |
| `reasons` | string[]? | One line per occurrence, explaining why the run went back. |

Artifact:

| Field | Type | Meaning |
|---|---|---|
| `artifact_key` | string | Identity. |
| `title` | string | Name of the artifact. |
| `kind` | "screenshot" \| "log" | Decides how the tile previews it. |
| `step_key` | string? | The step that produced it. Pointing at the step finds the artifact. |
| `status` | string? | Short state word, such as "pending" or "passed". |
| `source` | image reference? | For screenshots, the picture to show. |
| `lines` | string[]? | For logs, the first lines to show in the tile. |
| `meta` | string? | Quiet line under the title. |
| `source_logo` | node? | Mark placed before the title, showing where the artifact came from. |

## Anatomy
1. Header: title, then the subtitle in muted text, with the iteration figure at the trailing side. The header also shows the total elapsed time, the total tokens, and the current run state as a status word.
2. Step row: one card per step, left to right in order, joined by a small arrowhead between neighbouring cards. Each card has three fixed lines:
   - name line: label, model mark and model name, and a status glyph;
   - summary line;
   - footer line: token figure, and tool tiles overlapping at the trailing side.
3. Loop arcs: one arc beneath the row for each loop, drawn from the `from_step` card back to the `to_step` card. Each arc carries a count bubble at its midpoint. Forward loops and loops that reference missing steps are not drawn.
4. Artifacts: a grid of small tiles beneath the arcs, one per artifact, each tagged with its step and, when given, its source mark.
5. Children slot beneath the artifacts.
6. Card layer: when a step, a count or an artifact is opened, a card appears showing its detail (see Interactions).

## States
Step:
- `queued`: body dimmed; status word "Queued"; the footer reads a placeholder dash rather than a figure; the summary reads "Waiting for its turn" when no summary is supplied.
- `running`: a soft wash in the agent's colour; a progress bar along the bottom edge; a shimmer across the card; the agent's mark animates. The bar fills to `progress` when given, otherwise sweeps.
- `done`: normal body; token and time figures are final.
- `failed`: an error-coloured edge; status word "Failed".

Run (derived from steps):
- Header shows "Running" with the name of the running step (for example "Running · Build"), "Done" when every step is done, and "Failed" when any step failed.

Loop count:
- Zero count: drawn dashed, with no spark; reads as a possible path.
- Non-zero count: drawn solid; the count rolls up to its value when it changes.

Artifact:
- `pending`: the tile shows only a neutral placeholder and its status word.
- Otherwise shows its preview (picture or first log lines).

Empty run (no steps): the header and an empty row region; no arcs, no artifacts.

Narrow container: steps stack vertically and the arcs run down the trailing side.

## Interactions
- Pointer, step card: opens the step card. Opening a second item replaces the first. Activating the open step again closes it.
- Pointer, count bubble: opens a loop card listing the route, the count and each reason, and highlights the two steps it connects.
- Pointer, artifact tile: opens an artifact card with its full preview, its step and its status.
- Hover (pointer only) on a step: brings that step's loops and artifacts forward and fades the rest. Hover on a count: highlights its two steps and fades the rest.
- Opening a step card shows: step number of total, status word, label, agent and model, the summary, the tools with their marks, and a footer with elapsed time, tokens and how many times this step was returned to. The footer's route line reads the return route when this step is a loop origin or target, for example "Review → Build".
- Closing: clicking the same item, clicking outside the card, or pressing Escape. Focus returns to the element that opened the card.
- Keyboard, Tab: moves through steps, then loop counts, then artifacts, in document order.
- Keyboard, arrow keys: Left and Right move to the previous or next step; Up and Down do the same when the row is stacked.
- Keyboard, Home and End: first and last step.
- Keyboard, Enter or Space: opens the focused step, count or artifact card.
- Keyboard, Escape: closes the open card from anywhere and returns focus to its trigger.
- Opening or closing any card calls `on_select` with the matching payload, or `null` on close.

## Motion (functional)
- On first view, step cards settle into place in order, loop arcs draw from origin to target, and count figures appear after their arcs.
- Between two neighbouring step cards only an arrowhead is shown.
- Arcs keep a small gap from the cards they touch.
- Running step: a shimmer across the body and a twinkling agent mark; the bar fills with a sheen and a bright leading edge.
- Ambient sparks: now and then a short highlight travels along each arc the run has actually taken (at least one occurrence). The spark is brightest at its head and fades along its tail. Arcs with zero count get no sparks.
- When a loop fires, a spark travels back along its arc immediately, and its count rolls up to the new value.
- Hover focus change: a short fade on non-focused parts.
- Reduced motion requested: all of the above are off. Steps change state instantly, counts show their final value, and arcs are drawn complete.

## Accessibility
- Steps, loop counts and artifacts are each a button that reports whether its card is expanded.
- A step's accessible name contains: its label, its position in the run ("step 2 of 5"), its status word, its model, its summary, its elapsed time and token figures, and how many times it was returned to.
- A loop count's accessible name states its trigger and route, for example "checks failed: QA back to Build, 2 times".
- A run-state change is announced politely, for example "Running · Build" or "Done".
- Opening a card with the keyboard moves focus into the card; closing returns focus to the trigger.
- Arcs, lines, sparks and the shimmer are decorative and hidden from assistive technology.
- Status is always a word in the accessible name, never a glyph alone.
- Focus indicator appears only for keyboard focus.

## Responsive
- Fills the width of its container. Steps share the row equally within a per-card width band. When there is not room for the minimum band, the gaps between cards narrow first.
- When the row still does not fit at its minimum band, the whole row scales down proportionally. The row never scrolls sideways.
- Below a narrow-container threshold, the steps stack vertically and the arcs run down the trailing edge.
- Card text is fixed in three lines. Long text ends in an ellipsis. When horizontal room is short, the tool tiles give way before the token figure does. On narrow cards the model shows only its mark, and its name appears in the opened card.
- Token figures use short notation with one decimal place when needed, such as 4.8K, 48K and 1.2M. Non-numeric values are omitted.
- Loops referencing unknown steps, forward loops and duplicate step keys are ignored.
- Artifacts flow into a wrapping grid of fixed-size tiles.
- Theme-aware: follows the host's light or dark setting, applied when an ancestor carries the dark class or the dark theme attribute.

## Composition hints
Card, status glyph, status badge, progress bar, tool tile cluster, arc layer with count bubbles, popover or dialog for the opened card, artifact tile grid, token and duration formatter, header with title and subtitle, iteration counter.

## Acceptance checks
1. Given five steps with one loop from step 3 back to step 2 and count 2, the arc connects card 3 to card 2 and its bubble reads 2.
2. A loop with count 0 is drawn dashed and carries no spark.
3. Setting a step to `running` with no progress value starts an indeterminate sweep; with `progress` 0.6 the bar fills to 60 percent.
4. Opening a step card with the keyboard moves focus into it; Escape closes it and returns focus to the step.
5. Tab order visits all steps before any loop count and all loop counts before any artifact.
6. A loop whose `to_step` comes after its `from_step` is not drawn.
7. A loop referencing a missing step key is not drawn and produces no error.
8. Pointing at a step fades all unrelated loops and artifacts, and brings its own forward.
9. With reduced motion requested, a count change applies at once and no spark is shown.
10. At a narrow container width, steps stack vertically and the arcs sit on the trailing side.
11. At phone width there is no horizontal page overflow.
12. The header run state reads "Running · <label>" while a step is running and "Failed" when any step has failed.
13. Token figures of 4800, 48000 and 1200000 display as 4.8K, 48K and 1.2M.
14. Each step's accessible name includes its status word and its position within the run.

## Amendment: structure and demo

**Archetype: horizontal step row with arcs underneath.** Cards sit in one row left to right. Return routes are drawn as arcs below the row, each with a count bubble. Artifacts sit below the arcs in a grid.

**Demo run (our own): "Release candidate", branch "app · release/2.4"**
- Steps, in order, one word each: Draft, Implement, Verify, Peer review, Scan.
  - Draft: complete; summary "Outlining the change set".
  - Implement: complete; summary "Applied the migration and config changes"; tools: repository, package registry.
  - Verify: failed; summary "Two integration checks failed"; tools: test runner, staging preview.
  - Peer review: running with progress 0.4; agent "Reviewer", model shown; tools: pull request.
  - Scan: queued; tools: dependency scanner, error tracker.
- Loops:
  - Verify to Implement: count 2, label "checks failed", reasons "Migration order broke a test" and "Timeout in the staging probe".
  - Peer review to Implement: count 1, label "changes requested", reason "Config key naming".
  - Scan to Implement: count 0, label "vulnerability", drawn dashed.
- Artifacts:
  - "Checkout screenshot, phone width" from Verify, status pending; screenshot kind.
  - "Checkout screenshot, desktop width" from Verify, status pending; screenshot kind.
  - "Build log" from Implement; log kind; a few lines of sample output.
  - "Dependency scan" from Scan, status pending; log kind.
- Header: title "Agent loop", subtitle "Release candidate · release/2.4"; iteration reads 1 plus the total count of loops fired, which is 3.

**Visible at rest:**
- Header with run state "Running · Peer review" and iteration 3.
- Five step cards; Verify in failed edge; Peer review in running wash with partial bar; Scan queued with placeholder dash.
- Two solid arcs from Verify and Peer review back to Implement with bubbles 2 and 1; one dashed arc from Scan with bubble 0.
- Four artifact tiles grouped under their steps.
- No card open.

**Acceptance checks (continued):**
15. The demo header reads iteration 3 and the run state "Running · Peer review".
16. Verify's failed edge and Peer review's running wash are visible at rest; Scan shows no elapsed figure.
17. The Verify to Implement bubble reads 2; the Scan to Implement arc is dashed and reads 0.
18. Pointing at the Verify to Implement bubble highlights Verify and Implement and fades the Scan arc.
19. Opening the Scan card shows the route line "Scan → Implement" and "Not yet" for its returns count.
20. The four artifact tiles appear in a grid beneath the arcs at desktop width, with the two Verify screenshots adjacent.
