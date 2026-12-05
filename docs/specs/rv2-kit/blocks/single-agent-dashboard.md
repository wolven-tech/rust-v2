# Single Agent Dashboard

Source item: affectUI Pro `blocks/agent-overview` (functional reference only; see README).

## Purpose
One agent's page in a dashboard. It answers four questions about a single agent on one page: what it did (tool use over recent days, and how its working time split), what it costs (tokens per run against a limit), how fast it answers (response latency by hour), and what it is doing now and when it runs next (the job it carries and the window in which it may run). Each quadrant is a self-contained card with its own detail view reached through an "Open" control. This block only arranges them; the cards keep their own behaviour.

Not for many agents side by side (use a fleet or monitor view) and not for stepping through one run's events (use a run inspector).

## Data
The block takes six card payloads and three optional labels. A card that is not supplied takes no room and the remaining cards reflow.

| Field | Type | Meaning |
|---|---|---|
| `heading` | string, optional | Heading above the cards, usually the agent's name. Without it the section has no visible heading and is labelled "Agent overview" for assistive tech. |
| `subheading` | string, optional | Quiet line under the heading, e.g. "This week". |
| `tool_activity` | ToolActivity | Tool calls per day over a window of days, broken out by tool. |
| `time_split` | TimeSplit | Per-day time in four states: working, tool calls, waiting on a person, idle. Totals per state for the window. |
| `token_budget` | TokenBudget | Tokens per run, each run tagged with its model, against a single limit. |
| `latency_range` | LatencyRange | Response time per hour, as a central value and a typical band, with a stable-range summary. |
| `run_transit` | RunTransit | The job currently in flight: source, destination, progress and estimated time remaining. |
| `run_window` | RunWindow | The permitted running window on a time ruler, the scheduled next run and what is running now. |
| `class_name` | string, optional | Extra class on the root for host layout. |

Shapes of the card payloads (names are ours):

- **ToolActivity**: `days` (ordered dates), `tools` (ordered list of `{ id, label }`, at most five), `counts` (per day, per tool), `today_total`, `window_total`, `window_label` (e.g. "14 days"), `open_href` (optional), `on_open` (optional).
- **TimeSplit**: `days`, `states` (ordered list of `{ id, label, role }` where role is working, tool or waiting, idle), per-day `durations`, `totals` per state with share of the whole, `total`, `on_open` (optional).
- **TokenBudget**: `runs` (ordered; each `{ id, tokens, model_id }`), `limit`, `average`, `over_count` (computed from runs above the limit), `models` (legend list of `{ id, label }`), `on_open` (optional).
- **LatencyRange**: `hours` (ordered), per hour `{ median_s, low_s, high_s }`, `current_s`, `stable_low_s`, `stable_high_s`, `on_open` (optional).
- **RunTransit**: `from` and `to` as `{ name, system }`, `job_label`, `progress` (0 to 1 or absent when unknown), `eta_ms` (remaining time, or absent), `started_at_ms`, `on_open` (optional). `clock_ms` is supplied by the host; every elapsed or remaining figure derives from it.
- **RunWindow**: `day_span` (start and end of the displayed span), `allowed` (one or more `{ start, end }` intervals when the agent may run), `next_run` (`{ job_label, starts_at_ms, duration_ms }`), `running_now` (optional, same shape plus `started_at_ms`), `on_move` (optional, called with a new start for a movable run), `on_open` (optional).

All figures are passed in already computed except the derived counts noted above. The block never fetches data.

## Anatomy
Reading order, top to bottom:

1. Heading and subheading, when given.
2. A two-column grid of cards in this fixed order:
   - Row 1: Tool activity, then Time split.
   - Row 2: Token budget, then Latency range.
   - Row 3: Run transit, then Run window.
3. Inside each card, a title with a one-line description, an "Open" control at the trailing edge of the title row, and the card's own visualisation with its headline figures.

Each card's internal anatomy:

- **Tool activity:** a small headline figure for today's total and the window total with its window label; a day-by-tool dot grid across the window, with one column per day and one row per tool; axis labels for a few reference days; tool identity is given by a legend and by the hover readout.
- **Time split:** a headline total; a stacked bar per day in the window; a row of four cells beneath, each with the state's name, its duration and its share.
- **Token budget:** a headline average per run with "avg / run"; a bar per run whose height is its tokens, with each run's model distinguishable from the legend; a limit line, visually distinct from the bars, with a "LIMIT" label and the limit value; a warning note with the count of runs above the limit; a model legend.
- **Latency range:** a headline current value and its label ("NOW"); a line of hourly medians over a shaded typical band; a "stable range" caption with the low and high values; hour ticks.
- **Run transit:** the two endpoints with their names and system names; a track between them with a moving marker placed by progress; a line beneath with the job label and the remaining-time figure ("ETA").
- **Run window:** a time ruler with hour labels; a shaded bar for the allowed interval(s); a "next run" row listing the job, its duration and a relative start ("Starts in ..."); a "Running now" tag when a run is active.

## States
- **Full:** all six cards supplied; the grid is complete.
- **Partial:** any card omitted; it is removed and the remaining cards reflow, keeping the fixed order of what remains. Two remaining cards sit side by side; a single remaining card fills the row.
- **No heading:** the block has no visible heading and keeps the assistive name.
- **Token over limit:** runs above the limit are visibly marked, and the over-budget note appears. Zero over-limit runs: the note is omitted.
- **Transit without progress:** the marker is shown at the track start with the ETA figure unchanged; with no ETA, the remaining figure is omitted.
- **Run window with nothing running:** the "Running now" tag is absent and the next-run row remains.
- **Run window with nothing next:** the next-run row states that no run is scheduled in the span.
- **Idle agent:** every time-split state is zero except idle; the tool grid is empty and shows zero totals.
- **Loading:** cards are not individually loaded by the block; the host passes a complete set or nothing. Hosts that stream data should supply each card with placeholders from their own loading states.
- **Live:** the host updates `clock_ms` and card payloads; elapsed figures, the transit marker and the "starts in" figure move with the host's clock. The block adds no timers of its own.

## Interactions
- **Open control on each card:** activates that card's own `on_open` (or follows its `open_href`). The block does not decide where it goes.
- **Tool activity grid, pointer:** hovering a day column highlights it and shows that day's per-tool counts in a small tooltip. Moving off the grid returns to the window totals.
- **Tool activity grid, keyboard:** focusing the grid steps through days with the arrow keys; the highlight and the day's counts follow the step. Escape releases the focus point and the grid returns to the window totals.
- **Time split and token budget bars, keyboard:** arrow keys step through days or runs; each step announces the day's or run's values.
- **Latency range, keyboard:** arrow keys step through hours; Escape releases the point.
- **Run window, keyboard:** when `on_move` is supplied and the running or next run is movable, arrow keys move it by a fixed step within the allowed intervals and call `on_move`. Without `on_move` the run window is read-only.
- **Pointer on the run window:** dragging a movable run follows the pointer and snaps to the ruler; release calls `on_move` once.
- **Tab order:** the cards are visited in reading order. Each card contributes its Open control and its interactive chart as one stop each: the chart first, then its Open control.
- **Keyboard, Enter or Space on Open:** activates the card's open handler.

Focus is never trapped. Pointer activity on a chart never changes another card.

## Motion (functional)
- Each card plays its own motion on first view and on data change, exactly as it does on its own page. The block adds no motion.
- Headline figures roll to new values as their card defines.
- Reduced motion requested: every card changes at once with no roll or sweep.
- Changing the set of cards (adding or removing one) reflows the grid without animation on the untouched cards.

## Accessibility
- The section carries a labelled region named by the heading, or "Agent overview" when no heading is given.
- Each card keeps its own labels, descriptions and keyboard behaviour as it does on its own page; the block does not override them.
- Each card's Open control has an accessible name that includes the card's title, e.g. "Open tool calls".
- Headline figures and their labels are read as words, including units ("1,800 calls over 14 days").
- The token budget's over-limit state is stated in words in addition to any colour.
- Time states in the time-split card are named by word, not colour alone.
- Keyboard users reach every chart point; the point's value is announced when it is focused.
- The grid order is the reading order; no content relies on position alone.

## Responsive
- Desktop width: two cards per row, all cards in a row sharing one height so the rows line up.
- Narrow container (measured from the block's own container, not the window): one card per row, in the same fixed order.
- The block follows its container width, so it can sit in a narrow side panel and still lay out as one column.
- Card contents scale within their cards; no card requires horizontal page scroll. Any chart that does not fit its card scrolls inside its own container, and its headline figures and Open control remain visible.
- Phone width: one column, no horizontal page overflow, every card readable.

## Theme
- Dark mode is built in and switches when an ancestor (usually the document root) carries the dark-theme marker either as a class or a theme attribute.
- All colour is meaning-bearing only through the state names and words; the theme never changes what a value means.

## Composition hints
Card with title row and an open control; grid of cards with a shared height; dot grid for day-by-tool counts; stacked bars with a legend; bar chart with a dashed limit line; line chart with a band; time ruler with interval shading; track with a progress marker; currency and token formatter; duration formatter; relative time formatter; a shared clock supplied by the host.

## Demo (gallery)

Layout archetype: a section with a heading and subheading above a two-column grid of six cards, all cards equal height.

Demo data (ours):
- Heading "Triage Agent"; subheading "This week".
- Tool activity: 14 days, five tools named "Search", "Fetch page", "Write note", "Run checks", "Open ticket". Today's total and a 14-day total of around one thousand eight hundred calls.
- Time split: one week, four states; working about half the time, tool calls about a sixth, waiting on a person about a quarter, idle the rest.
- Token budget: about twelve runs over the window, four models named "Model Alpha", "Model Beta", "Model Gamma" and "Model Delta"; a limit of 250k; at least one run above the limit.
- Latency range: hours 06 to 22; current value about two seconds; stable range roughly 0.7 to 2.0 seconds.
- Run transit: from "Legacy store" (system "Postgres", site "eu-west-1") to "Primary store" (system "Supabase", site "eu-central-1"); job label "Customer records move"; progress in progress; ETA about thirteen minutes.
- Run window: displayed span 08:00 to 12:00; allowed interval 08:00 to 11:30; next run "Reindex search", one hour long, starts in about seventeen minutes; running-now absent.

Visible at rest: all six cards populated; the grid is two columns; a limit line with one run above it; a running transit marker mid-track; a next-run row with a relative start; no loading placeholder; no card in an error state; no focused control.

## Acceptance checks
1. At desktop width the six cards form a two-column grid in the order: tool activity and time split, token budget and latency range, run transit and run window.
2. Each card shows its title, its Open control at the trailing edge of its title row, and its visualisation in that order.
3. Removing one card (e.g. latency) removes it from the layout; the remaining cards keep their order and reflow.
4. With no `heading`, the section still has an accessible name of "Agent overview".
5. In the token card, runs above the limit are visibly marked and counted in the note; with no run above the limit the note is absent.
6. Arrow keys on a focused tool-activity grid step through days; the highlighted day and its counts change to match; Escape returns the grid to its window totals.
7. Pressing an Open control calls that card's open handler and does not change any other card.
8. The run window is read-only when `on_move` is absent; with `on_move` supplied, a keyboard step moves a movable run and calls `on_move` once per step.
9. With reduced motion requested, every card's figures appear at their final value immediately.
10. At narrow container width the cards stack into a single column with no horizontal page overflow.
11. Changing the host clock advances the transit ETA and the next-run relative start without the block scheduling any timer of its own.
12. Every interactive chart point is reachable by keyboard and its value is announced in words when focused.
