# Wait Chain Timeline

Source item: affectUI Pro `components/critical-path` (functional reference only; see README).

## Purpose
Shows one agent run as bars on a shared timeline, one lane per agent. It marks the chain of steps that decided when the run ended, so a person can see which steps the run waited on. A person can then change a step's duration on the timeline and see whether the run would end sooner. Used to find where optimisation pays: a step on the chain shortens the run; a step with slack does not.

## Data
| Field | Type | Meaning |
|---|---|---|
| `title` | string, optional | Name of the run shown in the head. Default: "Agent run". |
| `lanes` | Lane[] | One per agent, drawn top to bottom in the given order. |
| `spans` | Span[] | Every step of the run. Durations and starts are in milliseconds from the start of the run. |
| `step` | number, optional | Amount one keyboard nudge changes a span's duration, in milliseconds. Default: 500. |
| `hint` | content or false, optional | A quiet line under the timeline until the person makes the first edit. `false` hides it. |
| `format_duration` | (ms: number) => string, optional | Formats every duration shown. Default: seconds below one minute, then minutes and seconds. |
| `on_change` | (what_if) => void, optional | Fires after every edit and after reset. |
| `class_name` | string, optional | Extra class on the root. |

Lane:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Identity of the lane. |
| `name` | string | Agent name shown in the lane label. |
| `model` | string, optional | Model name, shown as a small tag beside the name. |
| `logo` | mark, optional | Small mark placed at the lane's trailing side. |
| `color` | string, optional | Lane accent for its logo or tag. Not used for span tint. |
| `person` | boolean or string, optional | Marks a lane run by a person rather than an agent. |

Span:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Identity of the span. Used in `deps`. |
| `name` | string | Label on the bar and in the card. |
| `lane` | string | Id of the lane the span runs in. |
| `kind` | `"llm"` \| `"tool"` \| `"agent"` | Kind of step. Sets the bar's tint and the card's kind label. |
| `duration` | number | Length of the step in milliseconds. This is the value that what-if edits change. |
| `start` | number, optional | When the step really started, in milliseconds. A wait after this point is kept in every what-if. Omitted: the step starts as soon as its dependencies allow. |
| `deps` | string[], optional | Ids of the spans this step waits for. It starts when the last of them ends. Within a lane, spans run one after another, so a lane's own order is implied and need not be listed. |
| `logo` | mark, optional | Small mark on the bar. |
| `detail` | list of strings, optional | Files, references or inputs the step touched; shown in the card. |
| `failed` | boolean, optional | The step failed. Its bar is tinted as an error. |

What-if (passed to `on_change`):

| Field | Meaning |
|---|---|
| `durations` | Map of span id to the current duration. |
| `lanes` | Map of lane id to its span ids in order. |
| `end` | Current end of the run, in milliseconds. |
| `base_end` | End of the run as supplied, before any edit. |
| `critical` | Ids of the spans on the critical path under the current durations. |

Cycles in `deps` and unknown ids are ignored rather than raised. A missing connector line means a dependency was dropped for one of those reasons.

## Anatomy
In reading order:
1. Head: the run title on the leading side; a summary line below it; the reset control at the trailing side.
2. Summary line: span count, then the run's end under the current what-if and the end as supplied. Both are durations from the start of the run.
3. Scale header: a row labelled "Agent" at the leading edge, then time ticks across the timeline at regular intervals chosen to fit the width.
4. Lanes: one row per lane. Each row has a label area at the leading side (name, optional model tag, optional logo) and a track.
5. Span bars: one per span, placed on its lane's track at its start, with length equal to its duration. A bar shows its name, and its logo at the leading side when it has one. A drag handle sits at its trailing end.
6. Connectors: a line from the end of each dependency to the start of the span that waits for it. Connectors on the critical path are drawn solid and at full emphasis; the others are dashed and muted.
7. End line: a vertical line at the run's current end, spanning all lanes.
8. Baseline end line: a second, dashed vertical line at the end as supplied. It appears only once an edit has been made.
9. Hint line: beneath the lanes, until the first edit.
10. Result toast: after an edit, a short message beneath the timeline stating the change in the run's end, and the names of the spans on the critical path.
11. Span card: opens over a span. Holds, in order: the span name; its kind label; the agent name and model; the `detail` list when given; duration; slack; "After" (the dependencies it waited on); "Unblocks" (the spans that wait for it). Slack reads as a duration, or as "None" with a note that the span is on the critical path.

## States
- **Rest:** all bars shown at their supplied durations; the critical chain at full emphasis; other spans muted; reset control present but inert; hint line visible.
- **Dragging a handle:** the span's duration follows the pointer. The bars of dependent spans follow it, nearer ones closely, farther ones with a short delay. The end line and connectors track the bars continuously. A cursor-following label shows the new duration.
- **Edited (what-if active):** the reset control becomes active; the baseline end line appears; the hint line is gone; a result toast shows the change in run end.
- **Critical path changed:** when an edit moves the chain to another sequence of spans, the emphasis moves with it, span by span. The toast lists the new chain.
- **Span with slack:** bar muted, its card reads a slack duration. Shortening it does not change the run end.
- **Span on the critical path:** full emphasis; its card reads "None" for slack.
- **Shortened to the minimum:** a span cannot go below a small positive minimum duration; further keyboard or pointer shortening has no effect.
- **Failed span:** bar tinted as an error; the card carries the failed state.
- **Narrow bars:** a bar too short for its name shows its logo only, then nothing. Its card still gives the full name.
- **Reset:** all durations return to supplied values; the baseline end line disappears; the toast reports the return to the run as supplied; focus moves to the timeline when the reset control turns inactive.
- **Empty run:** no lanes or spans: head and an empty scale only; no end line.

## Interactions
- **Pointer, span body:** click opens the span card. A click that is part of a drag does not open it and does not leave a focus ring.
- **Pointer, span card:** dismissed by a pointer press outside it.
- **Pointer, trailing handle:** drag to lengthen or shorten the span. Its duration changes in steps of the `step` amount, or continuously, and is clamped at the minimum.
- **Pointer, reset control:** restores the supplied state.
- **Touch, handle:** a wider target than on pointer devices. A touch on the bar body scrolls the page; a tap opens the card.
- **Keyboard, Tab:** the timeline is one tab stop. The reset control is a separate stop.
- **Keyboard, Left and Right arrows:** move focus to the previous or next span on the same lane.
- **Keyboard, Up and Down arrows:** move focus to the nearest span on the lane above or below, judged by time.
- **Keyboard, Home and End:** move focus to the first or last span on the current lane.
- **Keyboard, Enter or Space:** opens or closes the focused span's card.
- **Keyboard, Escape:** closes the card; focus stays on the span.
- **Keyboard, Shift+Left and Shift+Right:** shorten or lengthen the focused span by one `step`. This is the keyboard counterpart of dragging the handle.
- **Keyboard, Alt+Up and Alt+Down:** move the focused span to the lane above or below, keeping its start.
- **Keyboard, R:** resets the what-if while a span is focused.

## Motion (functional)
- On first view, bars grow in from their start, one after another in order of start time.
- After an edit, every span that waits on the edited span slides to its new start, one after another in time order, each a short beat after the one before.
- While dragging, dependent spans follow closely; the more distant ones lag a little more.
- When the critical chain changes, emphasis moves along the new chain one span at a time.
- Connectors and the end lines are redrawn every frame while bars move.
- The toast fades in and out; it does not block the timeline.
- Reduced motion requested: all of the above is off; spans and lines jump to their final positions.

## Accessibility
- Each span is exposed as one focusable item with a name that reads its name, lane, duration, its duration before any edit, and its slack. Example form: "name, lane, 20 seconds, was 22 seconds, 0.4 seconds slack".
- The timeline is one tab stop; arrow keys move between spans; the grid is not exposed as individual cells to Tab.
- Each edit is announced once it lands: the change in run end, and the names of the spans now on the critical path.
- The focus ring shows only for keyboard focus. Pointer interactions never leave a ring and never select text.
- Critical and non-critical spans differ by more than colour: the critical chain also carries solid connectors and the word "critical" in the card.
- Colour is never the only signal for failed spans; the card states the failure.
- Reduced motion is respected throughout.

## Responsive
- Fills its container's width. The time scale stretches to fit, so the timeline never scrolls sideways.
- Below a narrow breakpoint, lanes keep only their small pixel marks in place of names; the hint line is hidden.
- On touch-capable devices, handles are enlarged and a bar body opens its card on tap instead of starting a drag.
- Long names end in an ellipsis; a bar too small for its name shows only its logo, then nothing.
- The span card stays within the viewport and does not cover the handle it belongs to when the card would overflow.
- Works in light and dark themes; follows the host's theme setting.

## Composition hints
Card for the container; toolbar button for reset; a horizontal grid of lanes with a shared time scale; positioned rectangles for bars and their handles; SVG or canvas overlay for connectors and end lines; popover for the span card; toast for the result message; a duration formatter; a dependency-graph solver for the critical path (longest path through `deps` and lane order); keyboard handler for the arrow, shift and alt combinations; live region for announcements.

## Acceptance checks
1. A run whose spans are all on one chain shows every span at full emphasis and every connector solid; there is no muted span.
2. Shortening a span that has slack does not change the run's end, and the result toast says so.
3. Shortening a span on the critical path lowers the run's end by the amount the chain shortened, and the toast reports the new end.
4. When a shortening moves the critical chain to another sequence of spans, the emphasis and the toast's chain list change with it.
5. After the first edit, the baseline end line appears beside the current end line; the hint line is gone.
6. Reset restores every duration, removes the baseline end line, and moves focus to the timeline when the reset control becomes inactive.
7. Pressing Shift+Right on a focused span lengthens it by one step; pressing Escape with its card open closes the card and leaves focus on the span.
8. Pressing Alt+Down on a focused span moves it to the next lane down and keeps its start time.
9. A card for a span with slack shows that slack as a duration; a card for a span on the critical path shows "None" with a note that it is on the critical path.
10. A `deps` entry that names an unknown span, or that closes a cycle, does not throw; the run renders without that connector.
11. With reduced motion requested, a shortening applies at once with no sliding bars.
12. At phone width the page has no horizontal overflow; the timeline remains usable within its own bounds.

## Amendment: structure and demo

**Archetype: one run on a shared timeline.** A single panel with a head, a time scale across the top and a stack of agent lanes beneath it. Bars sit on the lanes; connectors run between them; the end line closes the view on the right.

**Parts that must exist:** head with title, summary line and reset control; scale header; lane rows with labels; span bars with handles; connectors; end line; hint line; span card opened on demand.

**Demo data (ours):** run title "Release run 12". Lanes: Scout, Builder, Checker, Narrator, Localiser, Snapper, Reviewer; one lane carries a model tag on each agent, and each agent has a small logo. Eight spans in all:
- "Plan the change" (agent, Scout), start, no deps.
- "Read the issue" (tool, Scout) and "Search the code" (tool, Scout), both depending on the plan; they run one after another on Scout's lane.
- "Write the fix" (llm, Builder), depending on the two Scout steps; its detail lists two file paths.
- "Draft the notes" (llm, Narrator), depending on the fix; shorter than the fix, so it has slack.
- "Run the tests" (tool, Checker), depending on the fix.
- "Translate the notes" (llm, Localiser), depending on the draft.
- "Capture screens" (tool, Snapper), depending on the translation.
- "Final review" (llm, Reviewer), depending on the test run and the screens.

On this data, the critical chain runs from planning through the fix, the test run and the final review; the drafting and translation chain has slack until the screens step. Shortening the translation step is a useful what-if that changes the chain at the screens step.

**Visible at rest:** head reading "Release run 12" with a summary line giving 8 spans and the run's end; scale ticks; all seven lanes; the critical chain at full emphasis; the muted drafting branch; the hint line beneath the lanes; the reset control inactive; the end line at the run's end; no baseline end line; no card open.

**Acceptance checks (continued):**
13. The demo shows seven lanes in the order given, and eight spans.
14. The critical chain at rest runs through "Write the fix", "Run the tests" and "Final review" with solid connectors.
15. "Draft the notes" shows as muted with a slack duration when its card is opened.
16. After the first edit on "Translate the notes", the baseline end line appears and the hint line disappears.
17. The reset control is inactive at rest and becomes active after an edit.
18. With the demo at phone width, lane labels reduce to their marks and the hint line is hidden; no horizontal page scroll.

## Open points for the implementer
- The summary line shows two durations: the run's end under the current what-if and the end as supplied. The wording that pairs the first figure with the second is not specified; keep the two figures labelled distinctly and choose the phrasing independently.
- The minimum duration a span can reach is not stated by the source; choose a small positive floor and document it.
- The step amount for keyboard and drag snapping is a configuration value. The source's default is 500 ms; implement the same default and make it configurable.
