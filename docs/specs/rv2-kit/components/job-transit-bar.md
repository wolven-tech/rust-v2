# Job Transit Bar

Source item: affectUI Pro `components/run-transit` (functional reference only; see README).

## Purpose
A single long-running job shown as a journey: a named origin on the left, a named destination on the right, and a bar between them that fills as the job advances. A small agent mark rides at the leading edge of the fill, so a person sees who is carrying the job, where it is going, how far it has got and how long is left, at a glance. Used as one tile on a dashboard next to other agent tiles, not as a list of many jobs.

## Data
| Field | Type | Meaning |
|---|---|---|
| `from` / `to` | `{ code: string; label?: string }` | Origin and destination. `code` is the large name; `label` is the muted line under it. |
| `progress` | number | Fraction complete, 0 to 1. |
| `status` | `"running" \| "paused" \| "done" \| "failed"` | Lifecycle position. Drives the bar's treatment and the pill's text. |
| `eta_ms` | number, optional | Time left in milliseconds. Shown in the pill while the job runs. |
| `took_ms` | number, optional | Total duration in milliseconds. Shown in the pill once the job is done. |
| `agent` | `{ id: string; name: string }` | The agent carrying the job. `id` selects the agent mark; `name` is its label. |
| `title` | string, optional | Heading on the frame. Default: "Job progress". |
| `icon` | node, optional | A small mark before the title. Default: a route glyph in the accent colour. |
| `action_label` / `on_action` | string / () => void, optional | Button at the top trailing edge. Shown only when `on_action` is given. Default label: "Open". |
| `class_name` | string, optional | Extra class on the root element. |

Input hygiene:
- `progress`, `eta_ms` and `took_ms` that are not finite numbers are treated as absent or clamped. Progress below 0 becomes 0, above 1 becomes 1. A negative time is treated as 0.
- `took_ms` is only meaningful with `status: "done"`. The host should pass both together.

## Anatomy
In reading order, inside one framed card:
1. Header row: optional icon, the title, and the action button at the trailing edge when `on_action` is given.
2. Endpoint row: the origin at the leading edge, the destination at the trailing edge. Each shows `code` in large type with `label` beneath it in muted type. The origin and destination are aligned to the same baseline.
3. Centre pill: sits on a faint connecting line between the two endpoints, centred horizontally. It shows the time figure: an eta while running or paused, the took-time once done, and a status word when there is no time figure to show.
4. Track: a full-width horizontal bar beneath the endpoints. The filled portion grows from the leading edge to `progress`.
5. Agent mark: a small mark at the leading edge of the fill, carrying the agent identity. It travels with the end of the fill.

The track is the only element that spans the card's full inner width. Everything else is aligned to the two endpoints.

## States
- **Running:** the fill grows with progress. The bar carries a continuous light sweep moving along the fill, which signals work in progress. The pill shows the eta counting down. The agent mark is animated.
- **Paused:** the fill is held at its current progress. No sweep. The pill still shows the eta, frozen at the last value supplied. The agent mark rests.
- **Done:** the fill runs to the end of the track. No sweep. The pill shows the took-time in place of the eta. The agent mark rests at the trailing end of the fill.
- **Failed:** the fill keeps its last progress and takes the failure treatment for the bar. The pill shows a failure word in place of a time figure. No sweep. The agent mark rests.
- **Zero progress:** the fill has no visible width; the agent mark sits at the leading edge of the track.
- **Action present:** the button appears in the header. Without `on_action`, the header has no button and no trailing control.

Transitions: a change of `status` swaps the pill text in place with a short rise. A change of `progress` moves the fill and the agent mark together. The host drives every change by supplying new props; the component runs no timer of its own for the eta, so the host owns the countdown.

## Interactions
- **Pointer, action button:** calls `on_action`.
- **Pointer, track, endpoints and pill:** no effect. The journey is display only.
- **Keyboard, Tab:** the action button is the only focusable element when it is present. The track, pill and endpoints are not in the tab order.
- **Keyboard, Enter or Space on the action button:** calls `on_action`.
- Hover on a truncated endpoint name reveals its full text.

## Motion (functional)
- Fill growth glides to each new progress value; it does not jump.
- The sweep is present only while running.
- The agent mark animates only while running. It rests when paused, done or failed.
- Pill text changes with a short vertical rise.
- With reduced motion requested: fill changes apply at once, the sweep and the agent mark animation are off, and the pill text changes without the rise. The information shown is identical.

## Accessibility
- The track is exposed as a progress indicator with its percentage as the current value, reported as a whole number from 0 to 100.
- The progress indicator's accessible name is a sentence that states the agent, the origin and destination names, and the time figure or status word. Example form, in our own words: "<agent name> carrying <origin> to <destination>, <percent>%, <time phrase>".
- The pill's time figure is included in that name; the status word is included when no time figure is shown. A status is always expressed in words, never only by colour or motion.
- Endpoints are read as part of the accessible name, not as separate announcements.
- The action button is a plain button with a visible focus indicator and its own accessible name equal to its visible label.
- Announcement of progress updates is not spoken on every change; the host should announce status changes (e.g. to done or failed) through its own live region if it needs them.
- Decorative motion (sweep, agent mark animation) is hidden from assistive technology.

## Responsive
- Adapts to its container width, not the viewport.
- At narrow container widths, names and figures shrink and the card tightens its padding. The endpoint row, pill and track keep their order and alignment.
- Long endpoint names and the agent name truncate with an ellipsis; the full text is available on hover and in the accessible name. The centre pill is never truncated and does not shrink below its content; the endpoint names give way to make room for it.
- At phone width the card never causes horizontal page scroll.
- Theme-aware: follows the host's light or dark setting when the host sets it on an ancestor element. The host can override the accent, the fill and the failure treatment.

## Composition hints
Card with header; icon and title; quiet button for the action; endpoint labels with a secondary line; a time pill whose figures do not shift width as they count; a progress track with an indicator; an agent mark keyed by id; a status-word lookup; a layout that responds to container width; a reduced-motion preference check.

## Acceptance checks
1. Given `progress` 0.25 and `status` running, the fill reaches one quarter of the track and the agent mark sits at the end of the fill.
2. Changing `progress` from 0.25 to 0.6 glides the fill to 60 percent; the agent mark moves with it.
3. With `status` running and `eta_ms` 412000, the pill reads a countdown in minutes and seconds; it counts down only when the host supplies new values.
4. With `status` done and `took_ms` 754000, the fill is full, the sweep is absent, and the pill shows the took-time instead of an eta.
5. With `status` failed, the pill shows a failure word, no time figure is shown, and no sweep runs.
6. With `status` paused, the fill holds and the pill keeps the last eta; no sweep runs.
7. `progress` of 1.4 renders as full; `progress` of -0.3 renders as empty; `progress` of NaN renders as empty.
8. Without `on_action`, no action button renders. With `on_action` and no `action_label`, the button reads "Open".
9. Tab from the page reaches the action button and nothing else inside the card. Enter on it calls `on_action`.
10. The progress indicator's accessible name includes the agent name, both endpoint names and the time phrase or status word, and reports the percentage as a whole number.
11. With reduced motion requested, a change of progress appears at once and no sweep or mark animation runs.
12. A long origin name truncates with an ellipsis and its full text is available on hover; the centre pill keeps its full text.
13. At phone width the card fits the viewport with no horizontal page scroll.
14. Changing `status` swaps the pill text; the old and new text are never both shown.

## Amendment: structure and demo

**Archetype: single journey bar.** One card with a horizontal track between two named endpoints. The centre pill sits on the connector line above the track.

**Parts that must exist**
- Header: icon, title, and an action button shown only when a handler is supplied.
- Endpoint row: origin and destination, each with a large name and a muted sub-label.
- Centre pill with the time figure or status word.
- Track with a filled portion and an agent mark at the leading edge of the fill.

**Gallery demo (our own names and values):**
- Title: "Nightly export". Action label: "Open".
- Origin: code "Warehouse", label "eu-west-2". Destination: code "Archive bucket", label "cold tier".
- Agent: id "exporter", name "Exporter".
- Status: running. Progress: 0.4. Eta: 9 minutes 30 seconds in the first frame.
- Icon: the default route glyph.

**Visible at rest in the gallery:** one running card, fill at 40 percent, agent mark at the fill end, eta pill, sweep active, the action button in the header. No done or failed state is shown at rest.

**Demo behaviour:** the gallery loops its running state so the fill and eta visibly move while the reader watches. The loop resets the progress to its starting value and counts the eta down from there.

**Acceptance checks (continued)**
15. The gallery card shows the title, both endpoints with their sub-labels, the eta pill, the track at the stated progress, and the action button, in that order from top to bottom.
16. Rendering the same card with status done shows the took-time pill, a full track and no sweep. With status failed it shows the failure word and no time figure.
17. The action button in the gallery shows its label "Open" and is the only focusable control inside the card.
