# Run Time Window

Source item: affectUI Pro `components/run-window` (functional reference only; see README).

## Purpose
A draggable block on a time ruler that says when an agent is allowed to run, plus a live marker for the present moment. The person can move the block to a new start or end time, or drag either end, and the component reports the new window back to the host. Used where an agent has a permitted slot, such as a nightly job, a sync window or quiet hours for outreach, and where people need to see and adjust that slot at a glance. It is not a list of upcoming runs and it does not show how far a single run has progressed.

## Data
| Field | Type | Meaning |
|---|---|---|
| `range` | [number, number] | The ruler's span, in minutes from midnight. A span may run past 24 hours, for example 1320 to 1560, because labels wrap around the clock. |
| `start` / `end` | number | The window, in minutes from midnight. The component keeps it inside the ruler and at least two steps long. |
| `now` | number, optional | The present moment, in minutes. Supplied by the host; the component never reads the clock itself. |
| `onChange` | (start, end) => void, optional | Makes the window movable. Without it the window is fixed and its grips are passive. |
| `step` | number, default 5 | The grid the window and its grips snap to, in minutes. |
| `agent` | `{ id, name }`, optional | The agent that runs inside the window. Its mark and name sit on the block. |
| `label` | string, default "Run" | What runs. Shown under the ruler beside the window's length. |
| `title` | string, default "Run Window" | Heading on the frame. |
| `icon` | ReactNode, optional | Small mark before the title. Defaults to a calendar glyph. |
| `actionLabel` | string, default "Open" | Text of the button on the top trailing side. |
| `onAction` | () => void, optional | When given, the action button shows. Without it the button is absent. |
| `className` | string, optional | Extra class on the root element. |

Time formatting: all minute values are rendered as two-digit clock times. Ruler and labels are derived from `range`; the host does not supply tick positions.

## Anatomy
In reading order:
1. Header row: optional icon and the title at the leading edge; the action button at the trailing edge when `onAction` is given.
2. Preview surface: the ruler and window sit inside a framed area, centred.
3. Ruler: a row of time labels across the top, with tick marks beneath. Labels sit at the ends of the range and at regular intervals between them.
4. Track: a horizontal band beneath the ruler carrying the window block and the now line.
5. Window block: a block spanning `start` to `end`. It carries the agent's mark and name, and a grip at each end. The grips are visible only when the window is movable.
6. Now line: a thin vertical line at `now`. It runs the full height of the track.
7. Status line beneath the track: the window's length in plain text with the label, and a state phrase at the trailing edge (see States).

## States
- **Movable:** `onChange` supplied. Grips are visible and the block shows a pointer affordance on hover and focus.
- **Fixed:** no `onChange`. The block cannot be moved; grips are not shown as handles and do not respond to input.
- **Before the window:** `now` is earlier than `start`. The status phrase states when the window starts. The now line sits left of the block.
- **Inside the window (running):** `now` falls within `start` to `end`. The part of the block behind the now line is shown in its stronger form; the status phrase states how much time remains. The agent mark is animated.
- **After the window (done):** `now` is later than `end`. The status phrase reads that the run is done. The block is shown at its settled form and no sweep runs.
- **Short window:** when the block is too narrow to hold both edge times, `start` and `end` join into one label such as "23:50–00:00". The label is not split.
- **Edge-hugging times:** a time label that would fall outside the card leans inward, so it never runs out of the frame.
- **Ticks by span:** the ruler's tick interval follows the span: every fifteen minutes for a short span, every hour for a medium span, every three hours for a long span.
- **Overlapping ruler times:** when the window's start or end is close to a ruler time label, that ruler label steps aside so the two do not collide.
- **Narrow container:** under a narrow width the agent name and the ruler's own times step aside; the component keeps the same overall footprint.
- **Dragging:** while a drag or grip move is in progress, the block follows the pointer, snapped to `step`, and the status phrase updates to the new values.
- **Clamped:** a move that would push the window outside `range` or below two steps stops at the limit; it does not wrap or reject.

## Interactions
- **Pointer, drag block:** moves the whole window, keeping its length, snapped to `step`. Calls `onChange` with the new start and end when the move settles.
- **Pointer, drag start grip:** moves only the start. The end stays fixed. The start cannot pass the end minus two steps.
- **Pointer, drag end grip:** moves only the end. The end cannot pass the start plus two steps.
- **Pointer, action button:** calls `onAction`.
- **Keyboard, Tab:** focus moves through the window, then its start grip, then its end grip, then the action button (when present).
- **Keyboard, ArrowLeft / ArrowRight on the window:** moves the window one step in that direction. With Shift held, moves it thirty minutes.
- **Keyboard, ArrowLeft / ArrowRight on a grip:** moves that end one step. With Shift held, thirty minutes. Moves past the other end are refused.
- **Keyboard, Enter or Space on the action button:** activates it as a normal button.
- Each move through keys calls `onChange` with the new values.

## Motion (functional)
- A change to `start` or `end` from the host glides the block to its new place rather than jumping.
- The now line moves along the track as `now` changes.
- While the window is running, a light sweep crosses the part of the block behind the now line.
- The agent mark has a small recurring twinkle while the window is running.
- Reduced motion: every change applies at once; the sweep and twinkle are off.

## Accessibility
- The window and both grips are slider controls. Each reports its time as text, for example "09:00 to 10:00" for the window and the single time for each grip.
- Slider value text updates as the person moves a control, so assistive tech hears the new time without a separate live region.
- The window length and its start are also plain text under the ruler, so a reader does not need to operate the sliders to learn the schedule.
- The action button has a visible text label and is announced by that label.
- A fixed window (no `onChange`) exposes its times as text and does not present its grips as operable.
- The status phrase is readable text, not colour alone.
- Focus indicators are visible on the window and on each grip.

## Responsive
- The component fills the width of its container and responds to that container's width, not the viewport.
- Under a narrow container width the agent name and the ruler's own time labels step aside. The component keeps the same height and footprint as other agent chart cards in a grid.
- The ruler's tick spacing follows the span, not the width, so the ticks stay meaningful as the width changes.
- At phone width the page does not scroll sideways.
- Dark mode is built in: it follows the host's light or dark theme setting.

## Composition hints
Card frame with header; icon and title; button; time ruler with tick marks; slider-based draggable block; now line; status text; agent mark and name; response to container width; reduced-motion preference.

## Acceptance checks
1. With `range` 510 to 690 and `start` 540, `end` 600, the block sits between the 09:00 and 10:00 positions on the ruler and the labels read 08:30 and 11:30 at the ends.
2. Pressing ArrowRight on the focused window moves it by one `step` and calls `onChange` with the new start and end; with Shift it moves thirty minutes.
3. Pressing ArrowRight on the end grip lengthens the window by one step; it cannot shorten below two steps.
4. Dragging the start grip past the end leaves the window at its minimum length; no reversed window is produced.
5. Without `onChange`, the window and grips ignore pointer and key input, and the grips are not operable.
6. With `now` before `start`, the status phrase states the start time; with `now` inside the window it states the remaining time; with `now` after `end` it states the run is done.
7. A window too narrow for two separate edge times shows one joined label.
8. A `range` spanning past midnight, such as 1320 to 1560, labels its ends with wrapped clock times and places the window correctly across midnight.
9. With `onAction` absent, no action button renders; with it present, the button shows `actionLabel` and calls `onAction` on activation.
10. With reduced motion requested, a change to `start` or `end` applies at once and the sweep is not running.
11. Under a narrow container width the agent name is hidden and no horizontal page overflow occurs.

## Amendment: structure and demo

**Layout archetype:** a single framed card, one row in a gallery, with a header row and a centred preview surface holding the ruler and window. It sits as one tile among other agent chart cards, so its footprint matches those tiles.

**Parts that must exist**
- Header: icon, title, and an action button at the trailing edge.
- Ruler: labelled ends and interior tick labels, with tick marks beneath.
- Track: a band with the window block and the now line.
- Window block: agent mark and name, start and end grips, and an active sweep while running.
- Status row: window label and length at the leading edge, state phrase at the trailing edge.

**Demo data (ours):**
- Title: "Weekly export". Icon: default.
- Agent: id "exporter", name "Exporter".
- Label: "Export run".
- Range: 08:00 to 12:00 expressed in minutes from midnight.
- Window: 09:00 to 10:00, step 5.
- Now: 09:20, so the window is running and a little under an hour remains.
- Action button: label "Details", with a handler supplied.
- Movable: yes, `onChange` supplied.

**Visible at rest:** one card; the ruler labelled at its ends and interior ticks; the window block across the middle of the track with the agent mark and name; the now line inside the window; the status text reading the export run's length and the remaining time; the action button at the trailing header edge; both grips visible.

**Acceptance checks (continued)**
12. The demo card shows the header, ruler, track and status row in that order from top to bottom.
13. The action button sits at the trailing edge of the header row and reads "Details".
14. The now line sits inside the window block, and the part of the block behind it is visibly stronger than the part ahead of it.
15. The status text states the remaining time, not a start time, while the window is running.
16. The demo card has the same footprint as the other agent chart cards in its gallery row.
