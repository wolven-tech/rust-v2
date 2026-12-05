# Time Allocation Strip

Source item: affectUI Pro `components/agent-time-split` (functional reference only; see README).

## Purpose
Shows where an agent's elapsed time went over a period, split into a small set of named parts such as working, waiting on a person, calling tools and idle. A thin strip of ticks gives the proportions at a glance; each part's duration and share sits beneath it. Used as a dashboard tile beside other agent charts.

## Data
| Field | Type | Meaning |
|---|---|---|
| `slices` | Slice[] | The parts, in reading order. Slice: `{ id, label, ms, color? }`. `ms` is the time spent in that part. |
| `tick_count` | number, default 60 | How many ticks the strip has. Range 12 to 160. Every part with time gets at least one tick. |
| `is_live` | boolean | The agent is working right now. The most recent tick of the first part then shimmers. |
| `title` | string, default "Time Allocation" | Heading of the frame. |
| `icon` | node, optional | Small mark before the title. Default: a timer mark. |
| `action_label` | string, default "Open" | Label of the button at the top trailing edge. |
| `on_action` | () => void, optional | When given, the action button shows. When absent, no button. |
| `format_duration` | (ms: number) => string | Renders every duration. Default: hours and minutes, e.g. "38h 48m". |
| `class_name` | string, optional | Extra class on the root. |

Derived values:
- Total is the sum of all valid part times.
- Share of a part is its time over the total, rounded for display.
- Parts with `ms` that is missing, negative or not finite count as zero.

## Anatomy
In reading order:
1. Frame header: optional icon, the title, and the action button at the trailing edge when `on_action` is given.
2. Summary line: the total time as a large figure, with a legend of the parts to its trailing side.
3. Tick strip: a row of thin vertical ticks. Each tick belongs to one part. Parts occupy contiguous runs of ticks in slice order.
4. Part row: one cell per part, each with a colour marker, the duration, and the share beneath it.

Every part has a distinct tone from the host palette. When `color` is not given, parts take the host palette's tones in order, then a neutral tone for any further parts.

## States
- **Idle at rest:** all ticks are filled in their part colour; all parts shown at full emphasis.
- **Live:** same as idle, plus the most recent tick of the first part shimmers.
- **Part hovered or focused:** that part's ticks and its legend item and cell stay at full emphasis. Every other tick, legend item and cell fades to a muted state.
- **Empty:** no parts with time. The strip shows no filled ticks; the total reads zero; no part cells are shown.
- **Single part:** all ticks belong to that part.
- **Many parts:** only the three largest parts keep their own identity. The remaining parts merge into one neutral part labelled with the count of merged parts, for example "Other (3)". Its time is the sum of the merged parts.
- **Tiny share:** a share below one percent reads as "<1%", never "0%".
- **Long durations:** above 100 hours the duration reads in days and hours, e.g. "4d 12h". Format is controlled by `format_duration`; this rule describes the default.
- **Long names:** when names are too long for the legend, the legend is hidden and each part cell carries its own name.

Transitions: a change in `slices` redraws ticks and cells; ticks take the new proportions without a re-entry animation.

## Interactions
- **Pointer over a part cell or legend item:** emphasises that part; fades the others (see States).
- **Pointer over a tick:** the same as hovering the part the tick belongs to.
- **Pointer leaving the component:** clears emphasis.
- **Pointer on action button:** activates `on_action`.
- **Keyboard Tab:** moves through the parts in order, each stop emphasising its part and keeping its ticks, then reaches the action button when present.
- **Keyboard Enter or Space on the action button:** activates `on_action`.
- Parts are not themselves activatable; they only show emphasis.

## Motion (functional)
- On first view, ticks grow in from left to right as a wave, one after another.
- The live shimmer runs only while `is_live` is true.
- Emphasis changes fade over a short, even transition.
- Reduced motion: the wave and shimmer are off; all ticks and emphasis changes apply at once.

## Accessibility
- Each part is a focusable stop whose accessible name includes its label, its duration and its share in words, e.g. "Waiting on you, 10 hours 41 minutes, 24 percent".
- The tick strip is decorative and hidden from assistive technology.
- Shares always sum to 100 percent across the displayed parts. Rounding is adjusted so no part is lost; the largest part absorbs the rounding difference.
- The total is readable as text; the legend and the part cells are the only accessible carriers of the breakdown.
- The action button has a visible text label.

## Responsive
- Responds to the width of its own container, not the viewport. The component keeps the same card size as sibling agent chart cards.
- At narrow container widths (below the narrow breakpoint of the container), the legend is hidden and each part cell carries its own name, so the breakdown is still readable.
- Tick strip and part cells reflow to the available width; the total figure never clips.
- At phone width the page never scrolls sideways.

## Theming
- Follows the host light or dark setting. Dark applies when an ancestor is in the host's dark mode.
- Part tones are themeable per part through the design tokens, with the host palette as fallback.

## Composition hints
Card with header, a stopwatch or timer icon, a button, a large numeric figure, a legend, a strip of thin bars, a grid of stat cells with share text, container-relative sizing, a number and duration formatter.

## Acceptance checks
1. With three parts of 10 hours, 5 hours and 5 hours, the total reads 20 hours and the tick counts split in the same proportions as the parts.
2. Hovering one part fades the ticks, legend items and cells of every other part, and the hovered part keeps full emphasis.
3. A part with a share under one percent displays "<1%".
4. Supplying five slices shows three named parts plus one neutral "Other (2)" part whose time equals the two merged parts together.
5. Negative or missing `ms` values count as zero and do not appear as negative shares.
6. Shares displayed for all parts sum to 100 percent.
7. With `is_live` true, only the most recent tick of the first part shimmers; with `is_live` false, nothing shimmers.
8. With `on_action` absent, no action button is rendered; with it present, Enter on the button calls it.
9. Tab order visits the parts in slice order before the action button.
10. Under a narrow container width the legend is hidden and each part cell shows its own name; the component keeps its size.
11. With reduced motion requested, ticks appear without the wave and the live shimmer does not run.
12. A total above 100 hours displays in days and hours.

## Amendment: structure and demo

**Layout archetype:** a single framed card, the size of a dashboard tile, with its header row above a summary line, a tick strip and a row of part cells.

**Parts that must exist**
- Header: icon, title, and the action button at the trailing edge.
- Summary line: the total figure at the leading edge, the legend at the trailing edge.
- Tick strip: a single row of thin ticks spanning the card width, in part order.
- Part cells: four cells in a row, each with colour marker, duration and share in muted text beneath.

**Demo data (ours):**
- Title: "Support agent, this week".
- Four parts in order: "Working" 25 hours 10 minutes; "Tool calls" 6 hours 30 minutes; "Waiting on you" 10 hours 40 minutes; "Idle" 3 hours 40 minutes. The live totals move slightly as the demo ticks, so the spec does not pin exact figures beyond these approximate values.
- `is_live` true.
- Action button label "Open".
- Default tick count.

**Visible at rest:** header with the timer icon, the title and the "Open" button; a total figure of roughly 46 hours; the legend with four labelled parts; a dense strip of ticks in four colour runs in part order, with the working run longest; four part cells with durations and shares summing to 100 percent; the most recent working tick visually distinct from the others because the agent is live.

**Acceptance checks (continued)**
13. The demo card shows the header, summary line, tick strip and four part cells in that order from top to bottom.
14. The four ticks runs appear in the order Working, Tool calls, Waiting on you, Idle, with the Working run the longest.
15. The "Open" button sits at the trailing edge of the header and is operable with the keyboard.
16. The demo shows no part hovered and no placeholder state at rest.
17. At phone width the card keeps its size as a tile and the breakdown remains readable through the part cells.
