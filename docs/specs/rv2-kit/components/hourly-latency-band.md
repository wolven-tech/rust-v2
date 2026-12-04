# Hourly Latency Band

Source item: affectUI Pro `components/latency-range` (functional reference only; see README).

## Purpose
Shows how quickly an agent answers across the day, hour by hour. Each hour is one vertical band that runs from its typical response time up to its slow-tail response time, so a reader sees both the usual speed and the tail at a glance. A target line marks the slow-tail limit the team wants to stay under; hours that breach it stand out. A headline figure shows the most recent hour and the range it sat in across the day. Built for a dashboard tile beside other agent tiles, live as new hours arrive.

Not for step-by-step timing of one run (that is a waterfall) or for per-agent timing (that is a comparison of units).

## Data
| Field | Type | Meaning |
|---|---|---|
| `hours` | HourPoint[] | Oldest first; the last entry is the current hour. Labels must be unique, because they keep each band in place as new hours arrive. Keep roughly 12 to 24 entries. |
| `target_ms` | number, optional | The slow-tail limit in milliseconds. Drawn as a horizontal line across the chart. Without it, no line and no breach styling. |
| `heading` | string | Label on the card's title bar. Default: "Latency Range". |
| `title_mark` | ReactNode, optional | Small mark before the heading. Default: a pulse glyph. |
| `action_label` | string, optional | Text of the button at the title bar's trailing edge. Default: "Open". |
| `on_action` | () => void, optional | Makes the button appear. Without it, no button. |
| `format_ms` | (ms: number) => string, optional | Formats every time shown. Default: milliseconds below one second (e.g. "840ms"); seconds with one decimal at or above one second (e.g. "2.4s"). |
| `class_name` | string, optional | Extra class on the root. (Host styling hook; not a behaviour.) |

HourPoint:

| Field | Type | Meaning |
|---|---|---|
| `label` | string | Hour label, e.g. "14" or "14:00". Plain hour numbers read as that hour on the hour. |
| `p50_ms` | number | Typical response time for the hour. |
| `p95_ms` | number | Slow-tail response time for the hour. |
| `runs` | number, optional | Number of runs in the hour. Shown in the hour's detail. |

Validation: a `p95_ms` lower than its `p50_ms` is swapped so the band is always drawn bottom-up. Values that are missing, not finite or negative are left out of the chart and not drawn as zero.

## Anatomy
1. Title bar: optional mark and heading at the leading edge; optional action button at the trailing edge.
2. Summary column (leading side of the body):
   - Current-hour badge: a small tag reading "Now" and the current hour's p95, marked as over target when it exceeds `target_ms`.
   - Headline range: the lowest p50 and the highest p95 across the visible hours, shown as "low – high".
   - Caption under the range: a short status word such as "Stable range" or "Slow tail" (see States).
3. Chart area (trailing side of the body):
   - One band per hour, in time order from left to right. Each band runs from its p50 up to its p95.
   - Target line across the full width when `target_ms` is given.
   - The portion of a band above the target is drawn in a warning treatment, separate from the normal band treatment.
   - A bar whose top exceeds the drawing ceiling is cut short with a visible break mark; its full value appears in its hover detail.
   - The current hour's band is drawn with the emphasis treatment.
   - Hour labels along the baseline, thinned so they do not collide.
4. Hover or focus detail: a small popover naming the hour, its run count, p95 and p50, anchored above the band.

## Scale
- The vertical scale follows the typical range of the data, not the single largest outlier. It leaves room above the 90th-percentile value and above the target line.
- Only a true outlier that exceeds that ceiling is cut.
- When the scale changes (new data or a new target), bands and the target line move to their new heights.

## States
- **Normal:** all bands at or below target, no breach styling. Summary caption reads "Stable range".
- **Breach:** at least one band's p95 is above `target_ms`. The above-target portion is drawn in the warning treatment. Summary caption reads "Slow tail"; the current-hour badge takes the warning treatment when now is over target.
- **Cut bar:** a band exceeds the ceiling; it is shown truncated with a break mark. Its hover detail shows the true values.
- **Hour selected:** one band is picked; the other bands fade back. The detail popover shows that hour.
- **Hour not selected:** all bands at full emphasis, the current hour emphasised.
- **Fewer hours than the label budget:** every label is shown.
- **Many hours or long labels:** labels thin out, counted back from the newest hour so the most recent label always shows.
- **Empty `hours`:** no bands, no target line unless given; the headline range and current badge show no figures; the chart area is empty and still occupies its space. (Behaviour inferred from the documented data rules, not observed.)
- **Single hour:** one band; its low and high are both its own p50 and p95.
- **Title action present:** button visible at trailing edge; without `on_action` the button is absent.

## Interactions
- **Pointer, hover on a band:** shows the hour's detail popover; moving away hides it.
- **Pointer, click on a band:** selects that hour (fades the others). Clicking the same hour again or clicking outside releases the selection. (Release behaviour inferred from the keyboard counterpart; confirm against the press-outside rule of comparable components.)
- **Pointer, the action button:** calls `on_action`.
- **Keyboard, Tab:** the chart is a single tab stop; the action button follows it.
- **Keyboard, Arrow Left / Arrow Right:** moves the selection one hour earlier or later and shows that hour's detail. The first press with no selection starts at the newest hour.
- **Keyboard, Home:** jumps to the oldest hour.
- **Keyboard, End:** jumps to the newest (current) hour.
- **Keyboard, Esc:** releases the selected hour and clears its detail; focus stays on the chart.

Arrow keys walk the hours in time order. A key press never scrolls the page.

## Motion (functional)
- On first view, bands grow upward from the middle line of the chart.
- A new hour arrives at the trailing edge; existing bands glide left to their new positions. The oldest band fades out at the leading edge.
- When the scale changes, bands and the target line glide to their new heights.
- Selecting an hour fades the other bands back, and releasing it restores them.
- With reduced motion requested, every change applies at once: no growth, no gliding, no fading.

## Accessibility
- The chart is one group with one tab stop. Its accessible name states the number of hours and how to step through them (for example, "Latency by hour, 16 hours; arrow keys show each one").
- When an hour is focused or selected, the group's description is that hour: its label, p95, p50 and run count, in words, e.g. "18:00, 313 runs, p95 2.0 seconds, p50 737 milliseconds".
- A breach is announced in words, not only by the warning treatment: the description says the hour is above target, for example "above the 2.0 second target".
- The current-hour badge and the headline range are readable text, not drawn only in the chart.
- Times and durations are read with their units spelled out.
- Focus ring is visible on the chart group when it has keyboard focus.
- Hover-only information is also reachable through focus and keyboard.

## Responsive
- Built on a container query. Above a comfortable width the summary column sits beside the chart; below a narrow container width the two columns tighten (the summary gets narrower, the chart keeps most of the width).
- The card keeps the same overall size as the other agent chart cards in the same grid; it does not change height with content.
- The oldest hours fade out at the leading edge of the chart when they do not fit, rather than clipping mid-band.
- The page never scrolls sideways at phone width; the card shrinks within its container.

## Theming
- Follows the host's light or dark setting. Dark is supported when an ancestor carries the dark marker (class or data attribute) the host uses for dark mode.
- Warning, emphasis and normal band treatments stay distinguishable in both themes.

## Composition hints
Card with title bar, a small pulse-style mark, a compact stat block with a status tag, a band or range chart drawn on a canvas or SVG, a target line, a popover for hover detail, a container query for narrow layouts, a time-label thinning helper, a unit formatter for milliseconds and seconds.

## Acceptance checks
1. With `target_ms` set and one hour's p95 above it, that band's above-target portion is drawn in the warning treatment and the summary caption reads "Slow tail".
2. With every p95 at or below `target_ms`, no band has breach styling and the caption reads "Stable range".
3. A p95 lower than its p50 is swapped; the band is drawn from the lower value to the higher, and the detail shows the values in their given roles.
4. Hovering a band shows a popover with the hour label, run count, p95 and p50 formatted by `format_ms`.
5. A band exceeding the ceiling is drawn cut short with a break mark, and its hover detail shows the full p95.
6. Tab reaches the chart group once; Left and Right step through hours in time order; Home goes to the oldest hour; End goes to the newest.
7. Esc releases the selected hour without moving focus off the chart.
8. The screen reader description for the focused hour includes its label, p95, p50 and run count, and states a breach in words when the hour is above target.
9. With `on_action` absent, the title bar shows no button; with it present, the button calls `on_action`.
10. With reduced motion requested, a new hour and a scale change appear at once with no gliding.
11. In a card at narrow container width, the two columns tighten and no text overflows the card.
12. Adding a new hour with a new unique label moves existing bands to the left by one position and keeps their labels attached.
13. At phone width the page has no horizontal overflow.

## Demo (gallery, our own data)
One card, titled "Support agent latency", with a pulse-style mark and an action button reading "Open". Sixteen hours, labels "00" through "15" written as plain hours, the last being the current hour. Typical times rise in the middle of the day and fall at night; p95 values sit well above p50 throughout. Target line set at 2.0 seconds. The current hour's p95 sits just under the target. Two or three hours in the middle of the day exceed the target, so the breach state shows at rest and the caption is "Slow tail" only if the current hour itself is over target; otherwise the caption is "Stable range" and breach bands are still visible.

Visible at rest: summary column with the current-hour badge, the low–high range and the status caption; the chart with sixteen bands, the target line, labels thinned to a subset, the current hour emphasised, and breach portions visible on the middle hours; no selection; no popover; action button present.
