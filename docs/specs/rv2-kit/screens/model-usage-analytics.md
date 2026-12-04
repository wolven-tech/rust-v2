# Model Usage Analytics

Source item: affectUI Pro `screens/agent-analytics` (functional reference only; see README).

## Purpose
A project-level analytics page showing which AI models a project's agents use, how many runs and tokens each model consumed, what it cost, and how often runs succeeded. A reader gets the overall picture from a strip of headline numbers, sees the trend per model in one multi-line chart, and reads exact figures per model in a table. Intended for platform, operations and finance readers who ask "which models, how much, how well" for one project over a chosen period.

Not for spend by provider and team inside a chat (see the spend planner screen), and not for one agent's tool calls.

## Data
| Field | Type | Meaning |
|---|---|---|
| `project` | string | The project shown in the page heading. Clicking it opens the project switch. |
| `projects` | `{ name, sub? }[]` | Projects offered by the switch. `sub` is a secondary line under the name. |
| `models` | `Model[]` or `(range) => Model[]` | Per-model figures over the selected period. A function is called again when the period changes. |
| `today` | Date | Last day of the period. The per-day chart counts back from it. |
| `onTab` | `(tab) => void` | Called when a different top tab is picked. |
| `onExport` | `(range) => void` | Called with the active period when Export is activated. |
| `loading` | boolean | Shows placeholders for numbers, chart and rows. |
| `empty` | boolean | Shows the no-runs state. |
| `workspace` | string | Name shown in the sidebar header. |
| `onNavigate` | `(label) => void` | Called with the label of a sidebar item. |
| `className` | string, optional | Extra class on the root. |

`Model`:

| Field | Type | Meaning |
|---|---|---|
| `name` | string | Model display name. |
| `maker` | string | Company that offers the model. Shown under the name, and with its logo where one is supplied. |
| `logo` | ReactNode, optional | Small mark for the maker. |
| `line_color` | token | Colour role for this model's line and legend swatch. Stable across periods. |
| `runs` | number | Runs that used the model in the period. |
| `tokens` | number | Tokens consumed in the period. |
| `cost` | number | Cost in the workspace currency. Formatted for display. |
| `success_rate` | number | Share of runs that succeeded, 0 to 1. |
| `last_used_at` | Date | Most recent run that used the model. |
| `series` | `{ day, tokens }[]` | Per-day tokens for the chart. |
| `previous` | `{ runs, tokens }`, optional | Figures for the prior period, used for the change markers. |

## Anatomy
In reading order:

1. **Sidebar.** Workspace name at the top. Main menu with five items: Overview, Agents, Model usage, Runs, Tools. "Model usage" is the current item. Below the menu: a shared-folders notice with dismiss, a getting-started progress block, and the signed-in user at the foot. The sidebar can be collapsed, and its edge can be dragged to resize it.
2. **Page header.** Heading naming the project. Beside it, a tab list: Overview, Agents, Models, Runs, Tools; "Models" is active. A settings control sits at the trailing end.
3. **Toolbar.** A period selector with four options (last 7 days, last 14 days, last 30 days, custom) and an Export action. A Runs control sits beside them.
4. **Strip of key numbers.** Four cells in one row: agent runs (count and change), success rate (percent and change in points), tokens used (count, change, and cost in the header), most used model (name only).
5. **Tokens by model chart panel.**
   - Header: title "Tokens by model", the period total, the change against the prior period, and a "View all" control.
   - Legend row: one toggle button per model, each with its line colour. All toggles start on.
   - Chart: a multi-line time chart, one line per shown model, with a y-axis scale label and x-axis labels for the first day, the middle day and "Today".
6. **Models table.** Columns: model, runs, tokens, cost, success, last used. Each row shows the model name with maker beneath, runs and tokens with their change, cost, success percent, and relative last-used time.
7. **Explanatory sections** (documentation chrome, not part of the screen itself): when to use, when not to use, installation, usage, API reference, keyboard, accessibility, motion, responsive, and related screens.

## States
- **Sample data (default demo state):** all sections populated, as described above.
- **Loading:** all numbers, the chart and the table rows are replaced with placeholders. The strip keeps its four cells. The page is marked busy. Period and tab controls remain usable.
- **Empty (no runs):** the strip shows dashes in place of numbers. The chart area is replaced by a note saying no runs have happened yet. The table shows no rows. Period, Export and tabs remain usable.
- **Period changed:** `models` is re-read for the new period. Numbers and chart update together. The custom period option opens a date range input and applies when both dates are set.
- **Model hidden via legend:** its line is removed from the chart and its legend toggle shows off. Its table row stays visible.
- **Model isolated via row:** the chart shows only that model's line. Activating the same row again restores all lines.
- **Row hover or legend hover:** the lines of the other models fade so the hovered line stands out. Fade ends when the pointer leaves.
- **Project switch open:** the project list is shown beneath the heading; the current project is marked.

Transitions: a period change animates bars and share widths to the new values; a line that is hidden or shown fades rather than jumping.

## Interactions
- **Pointer, project heading:** opens the project switch. Choosing a project changes the page content; it does not navigate.
- **Pointer, tab:** calls `onTab`. The active tab is the one with the emphasis mark.
- **Pointer, period option:** selects the period. Export then uses that period.
- **Pointer, Export:** calls `onExport` with the active period.
- **Pointer, legend item:** toggles that model's line on or off. At least one model must stay on; the last active toggle is disabled.
- **Pointer, table row:** isolates that model in the chart. A second press on the same row, or the same row again, shows all models.
- **Pointer, chart:** hovering a point shows a tooltip with the day, and each model's tokens for that day in its line colour.
- **Pointer, sidebar item:** calls `onNavigate` with its label.
- **Keyboard, Tab order:** page header tabs and period options come first. Then the legend toggles in model order, then the table rows. Chart points are reached after the legend, and are stepped with arrow keys.
- **Keyboard, Enter or Space on a legend toggle:** toggles the line (same rule for the last visible line).
- **Keyboard, Enter on a row:** isolates that model in the chart; Enter again on the same row restores all lines.
- **Keyboard, Arrow Up and Arrow Down on a row:** move focus between rows.
- **Keyboard, Arrow keys inside the chart:** step through the points; each step announces the day and every model's value for it.
- **Keyboard, Escape:** closes the project switch or the custom date input and returns focus to its trigger.

## Motion (functional)
- Pointing at a row or a legend item fades the other lines, so the one under the pointer stands out. Removed when the pointer leaves.
- Bars grow from their previous share to a new period's share when the period changes.
- Hidden or shown lines fade in or out rather than appearing abruptly.
- Placeholders show a sheen while loading.
- With reduced motion requested, fades and grow animations are off; changes apply at once.

## Accessibility
- Each table row is named with the model, its maker and all its figures (runs, tokens, cost, success, last used), so the row reads as one sentence.
- Legend items are toggle buttons; their pressed state is announced, and the name includes the model.
- The chart is a focusable, labelled group. Its points are read out as the reader steps through them, with the day first.
- Key numbers in the strip are announced as label plus value, and the change as words ("up 8 percent against the prior period"). Mid-animation values are not announced.
- Focus rings appear for keyboard use only, drawn inside the element's edge.
- Loading: the regions carry the busy state; the empty state is announced as text, not only as dashes.
- The project switch and the custom date range follow standard disclosure and dialog focus handling.

## Responsive
- Wide: strip shows four cells in one row; table shows all six columns.
- Narrower: the strip becomes two cells per row. The table drops the success and last-used columns; model, runs and tokens remain.
- Phone width: the table keeps model, runs and tokens; the chart keeps its full panel width and scrolls horizontally only inside its own container if its labels need room.
- The page never scrolls sideways at phone width; wide tables and charts scroll inside their own containers.
- The sidebar collapses to an overlay on narrow widths, opened from a control in the top bar.
- Dark mode is built in: it follows the host's theme setting, switching when an ancestor signals dark mode.

## Composition hints
Tab bar, select-style period control, toggle buttons for legend, a multi-line time chart with tooltip, a data table with row selection, number formatter with currency and compact notation, delta badge with arrow, skeleton placeholders, sidebar with collapse, project switcher popover, date range input for custom periods.

## Acceptance checks
1. Changing the period from 7 days to 30 days re-reads `models`, updates every number, and redraws the chart with 30 points per line.
2. Toggling a legend item off removes its line from the chart and keeps its row in the table; toggling the last visible item is refused.
3. Activating a table row shows only that model's line; activating the same row again shows all lines.
4. Tab moves from the period controls to the legend toggles in model order, then to the rows; Arrow Down and Arrow Up move between rows.
5. Stepping through the chart with arrow keys announces the day and each visible model's value for that day.
6. In the loading state every number, chart and row is replaced by a placeholder and the region is marked busy.
7. In the empty state the strip shows dashes, the chart area shows the no-runs note, and the table has no rows.
8. A success rate change is announced as a difference in points, not as a percent.
9. At phone width there is no horizontal page overflow; the table shows model, runs and tokens only.
10. Escape closes the project switch and returns focus to its trigger.

## Amendment: structure and demo

**Archetype:** a full analytics page. Sidebar on the left; page header with project heading and tabs; toolbar; strip of four key numbers; one wide multi-line chart panel; one table below.

**Demo data (ours):**
- Project: "Helpdesk Assist", with two other projects in the switch: "Ops Digest" and "Sales Triage".
- Workspace name in the sidebar: "Acme Labs".
- Period: last 14 days, with "Today" as the last day.
- Models (six, our names): "Atlas Large" by Lumen, "Atlas Compact" by Lumen, "Vega Pro" by Orbit, "Nimbus 4" by Cloudline, "Helix Mini" by Lumen, "Quill Lite" by Open Weave. Each has its own fixed line colour.
- Headline figures: about 12,000 runs, 94 percent success, about 48 million tokens and a cost of about 2,000 in the workspace currency; most used model "Atlas Large".
- Tokens by model: per-day series for every model; the largest model's line sits at the top of the chart.
- Table: one row per model with runs, tokens, cost, success and last used; the most recently used model shows "2 mins ago" style text, the least recently used shows "Yesterday".

**Visible at rest:** four headline cells settled; six legend toggles on; the chart with six lines; six table rows; the Models tab active; period "Last 14 days" selected; no placeholder; no row isolated.

**Acceptance checks (continued):**
11. At desktop width the strip shows four cells in one row and the chart and table sit below it at full content width.
12. All six legend toggles start on and the chart has six lines at rest.
13. The most used model in the strip matches the model with the largest token total in the table.
14. The table row names read as full sentences for assistive tech, with the model, maker and each figure.
