# Per-Run Token Ceiling

Source item: affectUI Pro `components/token-budget` (functional reference only; see README).

## Purpose
Shows how many tokens an agent's recent runs consumed against a per-run limit. The average across the shown runs leads the card. Each run is one bar, coloured by the model that served it, and any part of a bar above the limit is marked as over budget. A person can see at a glance whether runs are staying under the ceiling, which model caused the overruns, and how many runs went over.

It answers "how big were the runs against the limit, and which model burned them". It does not show where the tokens of one run went, how full a model's context was, or money over a billing period.

## Data
| Field | Type | Meaning |
|---|---|---|
| `title` | string | Heading of the card. Default: "Token Budget". |
| `runs` | Run[] | The runs to plot, oldest first. The last entry is the latest run. Keep roughly 20 to 40 entries: the recent stretch, not a full history. |
| `limit` | number | Tokens per run allowed. Drawn as a horizontal line with its number at the leading side. |
| `models` | Model[] | Models that appear in the runs. Supplies bar colours and the legend. |
| `icon` | ReactNode, optional | Small mark before the title. Default: a built-in token mark. |
| `on_open` | () => void, optional | Handler for the action button at the top trailing edge. The button appears only when this is given. |
| `action_label` | string, optional | Text of the action button. Default: "Open". |
| `format_tokens` | (n: number) => string | Formats every token count shown: average, limit, tooltip values and the axis. Default: thousands and millions with a short suffix, e.g. "184k" and "1.2M". |
| `class_name` | string, optional | Extra class on the root element. |

Run:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Identity of the run. Bars keep their place by this key as new runs arrive. Required. |
| `tokens` | number | Tokens the run consumed. |
| `model` | string, optional | Id of the model that served the run. When absent, or not found in `models`, the run is drawn in a neutral fallback style. |
| `label` | string, optional | Short caption for the run. Shown in the readout when present. |

Model: `{ id, name, color? }`. `name` appears in the legend and in readouts. When `color` is absent, the model takes the next swatch from a fixed rotation of five distinct swatches, in the order the models are listed.

Malformed values: a run whose `tokens` is not a finite number is left out of the chart and the average. A negative value is treated the same way. Counts are plain numbers; no unit conversion is applied.

## Anatomy
In reading order, top to bottom:
1. Frame header: optional icon, then the title at the leading edge; the action button at the trailing edge when `on_open` is given.
2. Summary line: the average tokens per run, with the label "avg / run" beside it at a smaller size; the limit marker in the middle of the line, reading "LIMIT" followed by the limit value; at the trailing edge, a count of runs over the limit, worded as "N over budget" (or "none over budget" when zero).
3. Chart area: one bar per run, left to right in run order. A horizontal limit line crosses the chart at the limit's height. A scale label at the limit height and a zero label at the base sit at the leading edge.
4. Hover readout: a small floating panel anchored near the focused or hovered bar. It shows a colour dot and the run's identity, the model name, then the token count. When the run is over the limit, it also shows by how much the run went over.
5. Legend: one entry per model, each with its colour swatch and name, in the order of `models`.

The card has a fixed size. The chart area is the flexible part.

## States
- **Empty:** no runs. The average reads zero, the over-budget count reads "none over budget", the chart area shows the limit line and its scale but no bars. The legend lists the models given.
- **Within budget:** every run at or under the limit. No bar carries the over-budget mark. The count reads "none over budget".
- **Over budget:** one or more runs above the limit. The portion of each such bar above the limit line is drawn in the over-budget mark, and the count reads "N over budget" with the correct plural.
- **Outlier scale:** one very large run does not stretch the whole scale. The vertical scale is set from the bulk of the runs, with headroom above the 90th percentile and above the limit. A bar taller than that headroom is cut at its top, and a small break mark shows the cut.
- **Selected run:** a run chosen by keyboard or pointer. The other bars fade back. The readout stays on the selected run.
- **Hovered run:** a bar under the pointer shows the readout; the other bars keep their normal emphasis.
- **Focused chart:** the chart carries a visible focus outline and is the single tab stop for the runs.
- **Scrolled out:** when more runs are supplied than fit, the oldest runs fade out at the leading edge, with a soft transition, and the latest run stays fully visible at the trailing edge.
- **Legend overflow:** up to four models are listed. With more than four, the legend shows the first three followed by a "+n more" entry. Legend entries that do not fit on the line are hidden rather than squeezed.
- **Narrow container:** the limit pill at the top of the chart steps aside. The limit still shows on the chart as its line and its scale label.

Transitions between states: a new run arriving is a state change of the run list, not a separate state.

## Interactions
- **Pointer, hover on a bar:** shows that run's readout, and the bar is emphasised.
- **Pointer, leave the chart:** the readout closes; the selected run, if any, keeps its readout.
- **Pointer, click on a bar:** selects that run. The others fade back, and the readout stays.
- **Pointer, click on the action button:** calls `on_open`.
- **Keyboard, Tab:** moves into the chart as one stop, then on to the action button when it exists.
- **Keyboard, ArrowLeft / ArrowRight:** walks the runs one at a time toward older (left) or newer (right). Each step updates the readout to that run's model, tokens and overage.
- **Keyboard, Home / End:** jumps to the oldest run and to the latest run.
- **Keyboard, Esc:** releases the selection, so the chart shows no selected run and the readout returns to the default latest-run view.
- **Keyboard, Enter or Space on a bar:** no effect beyond selecting it; the chart is not an activation target.

When the chart gets focus with no prior selection, the latest run is the starting position.

## Motion (functional)
- On first view, bars grow up from the base line.
- When a new run arrives, it enters at the trailing edge and the existing bars glide one slot toward the leading edge.
- When the scale changes (because the spread of values changes), the bars, the limit line and its scale label glide to their new heights.
- Selecting a run fades the others back; deselecting restores them.
- Reduced motion: all changes apply at once. The bars appear at full height with no gliding and no fades.

## Accessibility
- The chart is a single focusable group. Its accessible name states the average, the number of runs and how many are over the limit, e.g. "Tokens per run, 26 runs, 1 over the limit – arrow keys show each one".
- The focused or selected run is its description: model name, token count and, when over the limit, the amount over the limit, in words.
- The over-budget count is stated in words in the summary line, not only shown through the over-budget mark.
- Colour is not the only signal for a model. The legend pairs each colour with the model name, and the readout names the model.
- Over-budget information is available in words through the readout, not only by the mark.
- The limit value is stated in words in the summary line.
- The action button has its label as its accessible name.
- Changes to the over-budget count are announced politely when they happen, not on every new bar.

## Responsive
- The card sizes to its grid cell and keeps the same size as the other agent chart cards in a row.
- The chart uses a container query. Under a narrow container width, the limit pill in the summary line steps aside; the limit line and its scale label stay on the chart.
- At phone width the page never scrolls sideways. The chart's bars narrow to keep all runs visible, or the oldest runs fade out at the leading edge when space is short.
- The legend collapses to the overflow rule above before it squeezes.
- Dark mode is supported: the card follows the host theme when an ancestor carries the dark marker.

## Composition hints
Card with header row, icon, title, icon button or text button, a bar chart with a horizontal reference line, a floating readout panel, a legend of colour swatches, a focusable group, a container-query root, a number formatter.

## Acceptance checks
1. With runs of 120k, 180k and 300k tokens and a limit of 250k, the average reads 200k and the count reads "1 over budget".
2. The 300k bar has its portion above the 250k line in the over-budget mark; the other two bars carry no over-budget mark.
3. Hovering a bar shows a readout with its run identity, model name and token count.
4. Focusing the chart and pressing ArrowRight then ArrowLeft moves the readout one run forward then back; Home goes to the oldest run and End to the latest.
5. Pressing Esc releases the selection and the readout returns to the latest run.
6. With no runs supplied, the average reads zero, the count reads "none over budget", and the limit line and scale still show.
7. A run with no `model` is drawn in the neutral fallback style and its readout gives no model name.
8. A run whose `tokens` is not a finite number is absent from the bars and from the average.
9. Five models supplied: the legend shows three named entries and a "+2 more" entry.
10. A single run far above the rest is cut at the top with a break mark; the scale is set by the bulk of the runs.
11. With `on_open` supplied, the action button appears at the trailing edge of the header and calls `on_open` on activation; without `on_open`, no button appears.
12. At phone width there is no horizontal page overflow and the card keeps its cell size.
13. With reduced motion requested, a new run appears with no glide and no fade.
14. The accessible name of the chart includes the average, the run count and the over-limit count.
