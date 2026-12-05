# Call Log Waterfall

Source item: affectUI Pro `components/tool-calls-network` (functional reference only; see README).

## Purpose
Lists every model completion and every tool invocation an agent run made, one per row, in the manner of a browser network inspector. Each row carries a horizontal bar on a shared run clock, so a viewer can see at a glance which call was slow, which failed, which was retried, and how calls overlapped. Filters narrow the list to one kind of call; sorting reorders it; opening a row reveals that call's request, response and earlier attempts.

## Data
- `calls`: `{ id, name, detail?, kind: "llm" | "tool", status: "queued" | "running" | "done" | "failed", agent, start, end?, phases?, tokens_in?, tokens_out?, bytes?, code?, icon?, request?, response?, error?, retries? }[]`. Send the complete list on every update; `id` keeps a row in place and unseen ids append.
  - `name`: the model name for an `llm` call, the full tool name (for example `service.operation`) for a `tool` call.
  - `detail`: what the call was for, shown beside the name in one line.
  - `start` / `end`: milliseconds from the start of the run. Omit `end` while the call is still running.
  - `phases`: `{ queued?, waiting? }` in milliseconds. `waiting` is the wait for the first token on an `llm` call. The remainder of the bar is streaming or tool execution.
  - `request` / `response`: any JSON value or a string. Objects are pretty-printed; strings are shown as given.
  - `error`: one human sentence, shown on the row and in the details.
  - `retries`: `{ start, duration, code?, error? }[]`, oldest first. Earlier attempts of the same call.
- `agents`: `{ id, name, color? }[]`. Used for the agent column and the agent's marker. Without a colour, markers take the next colour in a neutral palette, in list order.
- `now`: the run clock in milliseconds. Supplied by the host; when omitted the component keeps its own clock while anything runs.
- `started_at`: epoch milliseconds. Used only when `now` is absent.
- `live`: whether the run still advances. Defaults to true while any call is `queued` or `running`.
- `open_id` / `default_open_id` / `on_open_change`: the call whose details are open. Controlled or uncontrolled. `on_open_change` receives the id and, when available, the call.
- `rows`: how many rows are visible before the list scrolls. The list height is fixed by this value and does not change as calls arrive.
- `title`: an accessible name for the list.
- `class_name`: an extra class on the root element.

## Anatomy
1. Overview strip: a bar across the run's full duration, with the run's time scale marked along it. A dragged or keyboard-chosen range can be selected here. The strip shows how many calls are in the current selection.
2. Filter row: a single-choice group with four options, `All`, `LLM`, `Tools`, `Errors`, and a `Retries` option. Each option shows its count. A search field sits at the end of the row and matches call names and agent names.
3. Column header: `Status`, `Name`, `Agent`, `Size`, `Time`, `Waterfall`. `Name`, `Size` and `Time` are sort buttons. The `Waterfall` header carries a legend of the bar's phases, shown as a tooltip.
4. Rows: one per visible call. Reading left to right: status mark, call name with its detail, agent, size (tokens for `llm` calls, bytes for `tool` calls, or a dash when neither is known), elapsed time, and the waterfall bar.
5. Waterfall bar: positioned by `start` and `end` on the run scale. Its leading portion shows the queued span, then the waiting span, then the active span. A failed call is marked at its end. Retries appear as small tick marks ahead of the final attempt.
6. Details panel: opens from the right of the list when a row is opened. It has tabs for request, response and retries, each with a copy action, and a summary of the call's identity and timing.
7. Footer: call count, failed count, total tokens (when any `llm` call reports them), total run duration, and a live indicator while the run continues.

## States
- `queued`: the bar shows only the queued span; the elapsed figure reads as pending.
- `running`: the bar grows with the run clock; its trailing edge is marked as live. The name and time read as in motion.
- `done`: bar is fixed at `end`; the status mark shows success.
- `failed`: the status mark and the bar use the failure treatment; the row's `error` is shown in its details and in its accessible label. Failed calls are never hidden by a filter other than `All`, `Errors`, or the search.
- Retried call: the row shows the final attempt's status. The retries are listed in the details and marked on the bar.
- Empty list: the overview and column header remain; the body states that there are no calls and the footer reads zero.
- Filter matches nothing: the body states that no calls match the current filter, with an action to clear it.
- Run complete: the live indicator disappears; the overview shows the whole run as selected.

## Interactions
- Filter: choosing an option immediately narrows the list. The footer counts follow the filter.
- Search: matches case-insensitively against name, detail and agent name. Clearing the field restores the list.
- Sorting: a click on `Name`, `Size` or `Time` sorts ascending; a second click reverses it; a third restores the default run order. The sorted column reports its direction.
- Overview selection: dragging across the strip picks a time range; the list and bar scale narrow to it. An arrow key on the strip picks a range, Shift with an arrow resizes it, and Escape clears it.
- Row open: a click or Enter or Space on a row opens its details. The details tabs switch with a click or with the left and right arrows.
- Live follow: while the run is live and the view has not been scrolled away from the newest call, arriving calls scroll into view. Scrolling up stops the follow; scrolling back to the bottom resumes it.
- Copy: each request and response block has a copy action that copies the block's text exactly as shown.
- Close details: a close control, or Escape, closes the details and returns focus to the row that was open.

## Accessibility
- The list is a treegrid. Exactly one row is in the tab order at any time. Arrow keys move between rows and cells; Page Up and Page Down move by a screenful; Home and End move to the first and last row.
- Enter or Space on a row opens its details. With details open, arrow keys still move the row focus and the details follow the focused row.
- Each row has one accessible name stating the call's name and detail, its kind, its agent, its status, and its elapsed time, for example "browser open, detail, tool call by Test Runner, failed, time".
- The filter group is a radio group: one tab stop, arrow keys choose an option.
- Column headers that sort report `aria-sort`.
- The overview strip is operable from the keyboard as described under Interactions.
- Focus indicators appear only for keyboard navigation. The search field has no focus ring; its border firms up on focus instead.
- Phase colours are never the only signal. The phase legend is available on hover and on keyboard focus, and every status also has a word in its accessible name.
- Details tabs follow the tabs pattern. The request and response blocks are focusable and scrollable, each with a labelled copy action.
- Live updates are announced politely and in summary only (for example, the failed count changing). Individual new rows are not announced one by one.

## Motion (functional)
- A newly arrived call enters at the bottom of the list, and its bar extends from its start over time rather than appearing whole.
- A running bar shows a continuous activity indication and a live trailing edge. Running names and times show a continuous shimmer.
- While the run is live, the waterfall scale follows the run clock and slides forward. When the run ends, a change of time range, or a re-sort, transitions smoothly to its new position.
- The details panel slides in from its side on open and out on close.
- Rows move to their new positions when sorted.
- An agent's marker has a subtle activity indication while one of that agent's calls is running.
- With reduced motion requested, every transition applies instantly and all continuous indications are off. The information carried by them remains visible as static state.

## Responsive
- The component fills its container's width and never scrolls the page sideways. Its list height is fixed, so content arriving during a live run does not shift the layout.
- Below a mid width threshold the agent column is removed. Below a narrower threshold the size column is removed as well, the search field moves onto its own row, and the details panel takes the full width of the component.
- At phone width the footer keeps its figures on one line and collapses the live indicator to a dot.
- Long names truncate with an ellipsis and show the full name on hover or focus.
- Large numbers are abbreviated in the list (for example thousands and millions as K and M, larger as B or TB) and are never clipped.
- Only rows in view are rendered, so a run with several hundred calls scrolls as smoothly as a short one.
- Dark mode is built in. It follows the dark-mode state of the nearest ancestor that declares one.

## Composition hints
Table with tree roles, segmented filter group, search input, sort buttons, time-range strip with pointer and keyboard selection, status and kind marks, waterfall bar, tabs, copy button, tooltip, number formatter, virtualised list, polite live region.

## Acceptance checks
1. A run with two `llm` calls and two `tool` calls shows four rows; selecting `Tools` shows exactly the two tool rows and the footer counts follow.
2. A call with an `end` omitted shows an elapsed figure that increases as `now` increases, and its bar extends to the run clock; a call with `end` set stops at `end` regardless of `now`.
3. A call with `phases.waiting` shows a visibly distinct leading segment on the bar, and its size equals the waiting value on the run scale.
4. A failed call appears under `Errors` and under `All`, not under `LLM` when it is a tool call, and its details show the `error` sentence.
5. A call with two entries in `retries` shows those attempts in the Retries tab and marks them on the bar; the row reflects only the final attempt's status.
6. Sorting by `Time` three times returns the list to the original run order.
7. Dragging across the overview to select a range narrows the rows to calls overlapping that range; Escape clears the selection.
8. Opening a row with Enter, moving to the next row with the down arrow while details are open, and pressing Escape returns focus to the first row.
9. Searching for an agent name lists only that agent's calls; clearing the search restores the list.
10. With a list of 500 calls, only rows in view are present in the document, and scrolling to the bottom with live follow active keeps the newest call visible.
11. At phone width there is no horizontal page overflow, and every row remains readable with its name and time.
12. Requesting reduced motion disables the shimmer, the bar growth and the slide-in, while the final state of each call is unchanged.

## Notes for the implementer
- Measured from the public preview only: the Preview tab with its seeded demo run was observed; the Code tab, installation and the interactive examples are part of the paid tier and were not inspected. Behaviour above that is not visible in the preview is taken from the component's published API and accessibility notes.
- Visual treatment (palette, spacing, exact sizes, type, bar geometry) is deliberately not specified here. The implementer chooses it from the kit's tokens.
