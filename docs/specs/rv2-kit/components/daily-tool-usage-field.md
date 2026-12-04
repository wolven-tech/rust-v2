# Daily Tool Usage Field

Source item: affectUI Pro `components/tool-activity` (functional reference only; see README).

## Purpose
A compact dashboard tile that shows which tools an agent called on each day over a recent window. Each day is a column and each tool is a row of dots; a dot's colour identifies the tool and its strength shows how busy that tool was that day. Beside the field sits a summary: today's call count, the total over the window, and how many days and tools it covers. Used as one card among other agent charts, so an operator can see at a glance which tools have been in use and whether activity is rising today.

## Data
| Field | Type | Meaning |
|---|---|---|
| `tools` | list of `{ id, name, color? }` | One row each, top to bottom, in the order given. `color` is optional; when absent, the tool takes the next colour from the fixed palette in order, wrapping after eight. |
| `days` | list of `{ label, counts }` | Oldest first; the last entry is today. `counts` maps a tool `id` to a number of calls. Labels must be unique. |
| `unit` | string, default `"calls"` | The noun used for counts in the summary and tooltips. |
| `title` | string, default `"Tool Usage"` | Heading on the card frame. |
| `icon` | optional mark | A small mark placed before the title. Default: a bolt mark in the accent colour. |
| `on_action` / `action_label` | optional callback / string, default `"Open"` | A button at the top trailing corner. It renders only when a callback is supplied. |
| `class_name` | optional string | Extra class on the root element. |

Derived values, not supplied by the caller:
- Today's total: the sum of counts for the last day across all tools.
- Window total: the sum of all counts across all days and tools.
- Day count and tool count: the lengths of `days` and `tools`.
- Per-tool intensity: each tool's count on each day, scaled against that tool's own busiest day across the window, so a rarely used tool still shows variation.

Number formatting for the summary: full grouped digits up to a threshold; above it the total is abbreviated to a short form with a unit suffix (for example, a value in the hundreds of thousands shows as a rounded thousands figure with a "k" suffix, and a value in the millions as a figure with an "M" suffix). Today's count is shown as a plain integer, grouped.

## Anatomy
The card has two regions side by side.

Frame header, in reading order:
1. Icon (optional) and title at the leading edge.
2. Action button at the trailing edge (only when a callback is given).

Summary region (leading column):
1. A "today" chip showing the label "Today" and today's call count, accented.
2. The window total, large, with the unit beside it in muted text.
3. A muted line stating the number of days and the number of tools.

Field region (trailing column):
1. A grid of dots: one row per tool in the order given, one column per day, oldest at the leading edge.
2. Day labels beneath the grid, thinned out when there are many days or long labels; the first and last day are labelled.

Each dot is a small circle. An unused dot (zero calls) is drawn at the faintest level in a neutral tone. A used dot takes its tool's colour, with strength increasing with intensity. The today column is the trailing column of the grid.

## States
- **Idle / resting:** full grid visible, no dot picked, summary shows today's count and window total.
- **Hovering a dot:** a tooltip appears beside the dot showing a colour swatch and the tool name on the first line, and the day label and call count on the second line.
- **Dot picked:** the dot is held as the current selection; the tooltip stays on it. The public description says that everything not on that dot's day or tool fades; the fade was not confirmed in the observed demo, so the implementer should treat fade-on-pick as the documented behaviour and verify it against this spec's acceptance checks.
- **Keyboard focus in the field:** one dot at a time has focus; its description is announced (see Accessibility).
- **Live update:** the today count and window total may change while the card is open, because the caller may replace `days` with new data. The observed demo advanced its totals while on screen. Changes to today's column update the summary without remounting the card.
- **Empty data:** no tools or no days: the field renders its frame and a plain line stating there is no activity to show. The summary shows zero.
- **Single day or single tool:** the field still renders; intensity scaling uses the same per-tool rule, so a single-day tool shows its one value at full strength.
- **Zero-count tool across all days:** its row renders entirely in the unused level; it is not hidden.
- **Duplicate tool ids or day labels:** undefined; the caller must avoid them. Duplicate labels break the one-to-one mapping used by the tooltip.

Transitions: a dot that lights up for the first time in its lifetime plays a single brief emphasis; repeat changes do not re-trigger it.

## Interactions
- **Pointer, hover over a dot:** shows the tooltip for that dot.
- **Pointer, leave the field:** the tooltip hides unless a dot is picked.
- **Pointer, click a dot:** picks it (see States). Clicking the picked dot again releases it.
- **Pointer, action button:** calls the action callback. The button does not affect dot selection.
- **Keyboard, Tab:** the whole field is one tab stop; focus enters onto the dot grid, and a further Tab moves to the action button when present, then leaves the card.
- **Keyboard, arrow keys:** ArrowLeft and ArrowRight move between days in the current row; ArrowUp and ArrowDown move between tools in the current column. The focused dot's tooltip and selection follow focus.
- **Keyboard, Home / End:** Home moves to the first day, End to the last day, in the current row.
- **Keyboard, Escape:** releases the current dot selection and returns focus to the field's resting position.
- **Keyboard, Enter or Space on a dot:** picks it, equivalent to a click.

The arrow key set is four-way (left, right, up, down) rather than row-only, so that both days and tools can be walked.

## Motion (functional)
- On first view, dots appear in a quick diagonal wave, from the leading-top corner outward.
- Picking a dot fades the non-matching dots (not on its day or not of its tool) to a lower emphasis; releasing restores them.
- A dot that lights up for the first time plays one brief emphasis pop.
- Reduced motion: the diagonal wave, fade transitions and pop are all removed; the final state appears at once.

## Accessibility
- The field is a single tab stop; within it, focus moves by arrow keys as described.
- The focused dot's accessible description states the tool name, the day label and the call count, in that order, using the unit given (e.g. "Code runner, day 23, 47 calls").
- Total, today's count, and the number of days and tools are plain text in the summary, so a screen reader reads them without needing the field.
- Colour is not the only signal: the tooltip repeats the tool name and count in text, and the summary carries the numbers.
- The picked dot is announced when selected; releasing it is announced as a return to the overview.
- Intensity is conveyed by strength and by the count in the description, not by colour alone.

## Responsive
- Built on a container query, not the viewport: the layout adapts to the card's own width.
- Under a narrow container width, the two columns become tighter and the dots become smaller, while the card keeps the same footprint as sibling agent chart cards.
- Day labels thin out as the day count or label length grows, keeping the first and last day labelled.
- The summary's total shortens with suffixes as the number grows so it does not wrap or overflow.
- When the card cannot fit both columns, the summary may sit above the field; the field itself stays fully visible without horizontal scroll.

## Theming
- Supports light and dark appearance. Dark mode activates when an ancestor carries a dark class or a dark theme attribute.
- Tool colours come from a fixed palette of eight entries, overridable per tool through `color`. The palette repeats after eight tools without `color`.
- Unused-dot and muted-text tones follow the surrounding theme.

## Composition hints
- Card container with a header and two-column body.
- Icon slot and action button in the header.
- Summary block: chip, large number, muted caption.
- Dot grid with per-cell tooltip and roving focus.
- Tooltip primitive that tracks a point.
- Number formatting utility for compact totals.
- Container-query support for responsive density.

## Acceptance checks
1. Given two tools and three days, the field renders six dots per row across three columns, with tools as rows and days as columns, oldest day at the leading edge.
2. The last day's total equals the sum of its counts across tools, and the window total equals the sum across all days and tools.
3. A tool whose counts are small still shows visible variation across days, because intensity is scaled against that tool's own maximum.
4. Hovering a dot shows a tooltip with the tool name, day label and call count; moving away hides it.
5. Clicking a dot picks it; clicking it again releases it; Escape releases it.
6. With ArrowRight pressed from the first dot, focus moves to the next day in the same tool row; ArrowDown moves to the same day in the next tool row.
7. Home and End move focus to the first and last day in the current row.
8. The field is one tab stop; Tab from the field reaches the action button when a callback is given, and not when none is given.
9. Each dot's accessible description contains the tool name, day label and count.
10. With reduced motion requested, no wave or fade animation plays and the final state appears at once.
11. Replacing `days` with a new last entry updates the today chip and window total without remounting the card.
12. With no tools or no days, the card renders its frame and a plain empty line, with zero totals in the summary.
13. A tool with a `color` keeps that colour; tools without `color` take palette entries in order and wrap after eight.
14. Under a narrow container width, the dots shrink and the summary remains readable without horizontal scroll.
