# Run Call Flame Graph

Source item: affectUI Pro `components/agent-flame-graph` (functional reference only; see README).

## Purpose
Draws one multi-agent run as a call stack. The whole run spans the width at the top; each agent beneath it occupies the stretch of the timeline it was active, and its model calls and tool calls sit below it. The width of every block answers "how much of the run went here", in time, tokens or cost, at every level of nesting. A person can zoom into any block so that it fills the width, inspect its own subtree, and zoom back out along a breadcrumb trail. Search lights up every call to one model or tool across the whole run.

It is a reading surface for a finished or in-progress run. It does not show each call's full input and output; that belongs to a row-by-row trace view.

## Data
Root: one `FlameNode`. The host supplies the whole tree; the component does not fetch.

`FlameNode`:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Identity across updates. |
| `name` | string | Display name. Agents show their name; LLM calls show their model; tool calls show the tool name. |
| `kind` | `"agent" \| "llm" \| "tool"` | Decides the block's treatment. |
| `start` | number | Milliseconds from the start of the run. |
| `end` | number, optional | Milliseconds from the start. Omit while the block is still running. |
| `status` | `"ok" \| "running" \| "failed"`, optional | Default `ok`. |
| `tokens` | number, optional | The block's own tokens. |
| `cost` | number, optional | The block's own cost. |
| `model` | string, optional | Model name, shown on LLM blocks and in search. |
| `tool` | string, optional | Tool name, shown on tool blocks and in search. |
| `detail` | string, optional | Free text shown on the card and matched by search. |
| `error` | string, optional | Failure text, shown on the card of a failed block. |
| `icon` | element, optional | A small logo for the model maker or tool, shown in the block, the breadcrumb and the card. |
| `children` | FlameNode[], optional | Calls and sub-agents started by this block. |

Rules the data must obey, and what the component assumes:
- A child lies inside its parent's time window.
- An agent's own tokens and cost are usually empty. Its totals are its own values plus the totals of its children. Only calls carry spend unless an agent is given its own value.
- Negative numbers and NaN count as zero everywhere.
- Siblings that ran in parallel overlap in time.
- A running block with no `end` is drawn to `now`. When `status` is `running` and an `end` is given, the block reaches to that end as the best known extent.

Props (all optional unless stated):

| Prop | Type | Meaning |
|---|---|---|
| `root` | FlameNode, required | The run. |
| `metric` / `defaultMetric` / `onMetricChange` | `"time" \| "tokens" \| "cost"` | What sizes the blocks. Default `time`. |
| `zoomId` / `defaultZoomId` / `onZoomChange` | string or null | The block filling the width. `null` means the whole run. |
| `query` / `defaultQuery` / `onQueryChange` | string | The search text. |
| `now` | number | The clock, in ms from run start, for a live run supplied by the host. |
| `startedAt` | number | Epoch ms of run start, for a clock the component should read itself. |
| `onRetry` | `(block: FlameNode) => void` | When supplied, failed blocks offer Retry. |
| `title` | string | The heading. |
| `rootLabel` | string | The first breadcrumb crumb. Default "Run". |
| `formatCost` | `(amount: number) => string` | Formats every cost. Default: dollars. |

Demo data for our gallery (ours, not affectUI's): a run titled "Nightly Publish" with a root agent "Release Coordinator" and three child agents: "Scope Agent" (one model call, one tool call), "Drafting Agent" (several model calls, two tool calls, one of them failed and retried by a sibling tool call), and "Review Agent" (still running, drawn to `now`). Totals and a spread of tokens and cost are chosen so that the three metrics rank the blocks differently.

## Anatomy
1. Header: the title; a live marker while the run is still going; a summary line with total elapsed time, total tokens and total cost; the metric switch; the search field.
2. Zoom path: a breadcrumb. The first crumb is `rootLabel`. Each zoomed level adds a crumb. The current level is marked and is not a control. Crumbs before it are controls.
3. Time axis: tick labels across the top of the graph, spaced to the current zoom. The axis rescales when the zoom or the metric changes.
4. Graph: one row per depth level. The root is the top row. Each block's left edge is its start and its width is its extent in the active metric, scaled to the zoomed span.
5. Block: a rectangle with the name and, when wide enough, a number pill showing its value in the active metric. Agents, model calls and tool calls are visually distinct by `kind`. Failed blocks are visually distinct from `ok` blocks. Running blocks are visually distinct from finished ones.
6. Card: opens for the focused or selected block. It shows name, kind, model or tool, status, start time, duration, tokens, cost, detail, error text where present, the icon, and a Retry action on failed blocks when `onRetry` is supplied.
7. Fixed-height graph region: ten rows are visible at once. Deeper trees scroll vertically inside the region.

## States
- **Complete run:** all blocks have an end; no sheen, no live marker.
- **Live run:** the live marker shows. Running blocks extend to `now`. The leading edge of each running block breathes. Agent marks in running agents animate. The summary totals update as costs and tokens arrive.
- **Failed block:** distinct treatment; its card shows `error` and, if `onRetry` is supplied, a Retry action.
- **Zoomed:** the chosen block fills the width; the zoom path shows the chain of levels; the axis spans that block only; blocks outside its subtree are not drawn.
- **Whole run (zoom null):** the zoom path shows only the root crumb.
- **Metric time / tokens / cost:** blocks are sized by the chosen metric; the number pill shows that metric's value. Switching the metric re-lays out the whole graph in place.
- **Search active:** blocks whose name, model, tool or detail match the query stay lit; the rest recede. Agents match on their name. A live status reports the match count. An empty query clears the lighting.
- **No match:** the match count reports zero; no block is lit.
- **Card open:** the card for the focused or selected block is visible; it closes when focus or selection leaves the graph and does not close while focus is inside it.
- **Narrow:** see Responsive.

Transitions: a zoom, a metric change or a rescale animates every block to its new position and width. A new child appearing on a running run is added at the right edge of its parent and grows as the run advances.

## Interactions
- **Click or tap a block:** zooms into it so that it fills the width and the zoom path gains a crumb. On touch, a tap zooms and keeps the card open until a tap elsewhere.
- **Click a crumb:** zooms to that level. Crumbs after it are removed from the path.
- **Click the zoomed block again:** zooms out one level.
- **Metric switch:** changes the sizing metric; the choice is a three-option radio group.
- **Search:** typing updates the query on each keystroke; matching lights up; the match count is announced politely.
- **Retry:** on a failed block, activating Retry in its card calls `onRetry` with that block. Pressing R on a focused failed block does the same without opening the card.
- **Keyboard inside the graph:** described under Accessibility.
- Pointer hover is not documented as opening the card in the demo; treat the card as opened by focus, selection or tap.

## Accessibility
- The graph is a tree with one block in the tab order at a time. Every block reads as its name, kind, status, time, tokens and cost.
- Arrow keys move within the tree: left and right move along a row; up goes to the parent; down goes to the first child; Home goes to the zoomed block.
- Enter or Space zooms into the focused block, or out of the zoomed one.
- Escape and Backspace zoom out one level from anywhere except the search field.
- A focused block shows its card. On a failed block, Tab moves into the card's Retry action, Shift+Tab and Escape return to the block, and R retries without the card.
- The metric switch is a radio group; arrow keys change the selection.
- The zoom path is a navigation landmark. The current level is marked as current. The match count is a polite live status.
- The search field shows a keyboard-only focus indication.
- Reduced motion turns off all movement described under Motion.

## Motion (functional)
- On first view the graph builds top-down, one depth row at a time.
- Zoom, metric change and axis rescale glide each block to its new place and width.
- Running blocks show a sweeping highlight across their body and a gently pulsing leading edge. Agent marks in running agents animate.
- The card eases in; crumbs slide in when the path grows.
- Reduced motion: all of the above are instant or off.

## Accessibility of motion
Motion carries no information that is not also in text. Running state is announced by the status word, not by the sheen.

## Responsive
- Fills its container's width; never scrolls sideways.
- The graph area has a fixed height of ten rows; deeper trees scroll inside it vertically.
- Blocks narrower than a threshold show no text; names that do not fit end in an ellipsis. The number pill appears only above a larger threshold.
- Narrow layout: the title and a search button sit on top; the metric switch spans the full width; the zoom path collapses to the root crumb, an ellipsis and the last crumb.
- Touch: tap zooms; the card stays open until a tap elsewhere.
- Theme-aware: follows light or dark from the theme set by an ancestor.

## Composition hints
Card, segmented radio group, search field, breadcrumb, graph of positioned blocks with a time axis, number formatter, currency formatter, live status region, fixed-height scroll region.

## Not confirmed in the spec room
These were not verified on the public demo and the implementer should pick a reasonable behaviour and note it:
- How two overlapping siblings are placed when they share a depth row.
- Whether a block whose value in the active metric is zero is drawn as a sliver or omitted.
- Whether hovering a block, as distinct from focusing or tapping it, opens the card.
- What an empty root (no children, no duration) renders.
- Whether the card's Retry adds any node to the graph beyond calling `onRetry`.

## Acceptance checks
1. A three-level run with one failed tool call renders the root spanning full width, its agents at the second level, and their calls below; the failed call is visually distinct.
2. Clicking an agent fills the width with it, adds one crumb, and the axis spans only that agent's window.
3. Clicking the zoomed block, Escape, and Backspace each zoom out one level; Home moves focus to the zoomed block.
4. Switching the metric from time to tokens to cost re-sizes every block and changes the number pill values; the summary line stays unchanged.
5. A search for one tool name lights every block with that tool name across the run and announces the count.
6. A failed block's card shows its error text and a Retry action; activating Retry calls `onRetry` with that block; pressing R on the focused failed block does the same.
7. With `now` advancing and one running block, that block's end moves with `now`; finished blocks do not change.
8. At phone width there is no horizontal page overflow; the graph scrolls only inside its own fixed-height region.
9. With reduced motion requested, zoom and metric changes apply instantly and the sheen and pulse stop.
10. Every block's accessible name contains its name, kind, status, time, tokens and cost.
