# Transit Route Map

Source item: affectUI Pro `components/agent-metro-map` (functional reference only; see README).

## Purpose
Shows one multi-agent run as a network diagram. Each agent is a route drawn in its own colour, each step is a stop, and routes meet at interchanges where work passes from one agent to another. A small marker travels along each route to show where that agent is now. A person can see at a glance who is working where, where work is handed over, what is still ahead, and which stop needs a decision.

Use it for a run where several agents work at once and their hand-overs matter. Do not use it for the life cycle of one agent (a state diagram fits) or for a strict lane-by-lane ownership view (a swimlane fits).

## Data
| Field | Type | Meaning |
|---|---|---|
| `stations` | Station[] | Every stop on the map. Each has a place on a grid: a column and a row. |
| `routes` | Route[] | One per agent. Lists its stops in order. |
| `heading` | string | Title of the section, also its accessible name. |
| `class_name` | string, optional | Extra class on the root element. |
| `on_approve` / `on_reject` | (station) => void, optional | Shown in the card of a waiting stop. The card closes after either is chosen. Approve and Reject appear only when both are supplied. |
| `on_select` | ({ station } \| { route } \| null) => void, optional | Fires when a stop's or a route's card opens, and with null when it closes. |

Station:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Identity. Duplicate ids: the later one is dropped. |
| `label` | string | Short name, one or two words. |
| `col`, `row` | integer | Grid place. Column is the step's position in time from left to right; row is the lane it sits on. |
| `label_side` | `"below" \| "above" \| "left" \| "right"`, optional, default `below` | Preferred side for the name. The component may move it (see Responsive). |
| `status` | `"waiting" \| "failed"`, optional | Waiting: a person must decide. Failed: the step broke. Other states come from the routes. |
| `detail` | string, optional | Longer text shown in the card. |
| `tools` | string[] or tool-mark list, optional | Tools used at this stop, shown in the card. |
| `duration` | string, optional | Elapsed time shown in the card, e.g. "2 s". Display only; the component does not measure it. |

Route:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Identity. |
| `name` | string | Agent name, shown in the legend and the card. |
| `stations` | string[] | Ids of the stops this agent visits, in order. Unknown ids are skipped. |
| `at` | string, optional | Id of the stop where this agent's marker sits. |
| `status` | `"running" \| "done" \| "idle"`, optional | `idle`: not started, no marker. `done`: arrived, whole route at full strength. `running`: marker shown. |
| `color` | string, optional | Route colour. If omitted, the first route is the primary accent and the rest take a palette in order. |
| `model` | string, optional | Model name shown in the card and the accessible name. |
| `logo` | node, optional | Maker's mark placed before the model name. |

## Anatomy
In reading order:
1. Heading and the optional style and theme controls (the host provides these; the component renders the map only).
2. Legend: one pill per route, showing its colour mark, its name and a small status mark. Each pill is a button.
3. Map canvas: the routes, the stops with their names, the markers and the light marks described below.
4. Card: opens beside a stop or a route. Holds the card's content and, when the stop is waiting and handlers are supplied, the decision buttons.

Parts on the canvas:
- **Route line**: a line through each route's stops, in its colour. Lines are drawn horizontal, vertical or diagonal only, so a route bends by 45 degrees at most.
- **Stop**: a marker on the line. An interchange (a stop shared by two or more routes) is drawn larger and carries a ring for each route.
- **Stop name**: text beside the stop. Placed on a free side of the stop; see Responsive.
- **Marker**: a small mark standing for the agent, placed on the line at its `at` stop.
- **Stop status light**: a small indicator on a stop: waiting shows a muted indicator and a pause symbol; failed shows an error indicator and a cross.

Card content for a stop, top to bottom: a status badge with the word for its state ("Passed", "Current", "Next", "Waiting", "Failed", "Not reached"), the duration when given, the stop name, the route name and its position ("stop 2 of 5"), the tools and the detail, then Approve and Reject when the stop is waiting and handlers are supplied.

Card content for a route, top to bottom: the route name, the model with its maker's mark, the position ("at <stop>, 2 of 5 stations"), and the list of its stops in order with each stop's state.

## States
Stop states, derived from the routes and `status`:
- **Passed**: every route that visits the stop has passed it. Drawn at full strength.
- **Current**: a route's marker sits here. Drawn with the marker's route colour.
- **Next**: a route is heading here from a stop it has already passed.
- **Not reached**: no route has arrived. Drawn at reduced strength.
- **Waiting**: `status "waiting"`. Shows a light and the waiting word; the card offers decisions.
- **Failed**: `status "failed"`. Shows an error light and the failed word.

Route states:
- **Running**: marker visible on its `at` stop; the stretch behind the marker is at full strength and the stretch ahead is faded.
- **Done**: no marker; the whole route at full strength.
- **Idle**: no marker; the whole route faded.

Other states:
- **Stop card open**: the stop is brought to the front and the other routes and stops fade back. One card is open at a time.
- **Route card open**: the route is brought to the front, its line stays full strength and the others fade. Its legend pill shows as pressed.
- **Route focused by hover or focus**: same emphasis as the open route card, without the card.
- **Nothing selected**: all routes at their resting strength.
- **Empty map** (no stations or no valid routes): the heading and legend show; the canvas is empty.
- **Dark theme**: the component follows the nearest ancestor that declares dark mode, using the host's dark-theme convention, and switches at once when it changes.

## Interactions
- **Pointer, stop**: opens that stop's card. Pointing at a stop without pressing brings its routes forward (hover emphasis) and fades the rest.
- **Pointer, route line**: opens that route's card; pointing at the line emphasises that route.
- **Pointer, legend pill**: same as pointing at the route line; press opens the route card.
- **Pointer, empty canvas or outside the card**: closes the open card.
- **Pointer, Approve or Reject**: calls the matching handler for that stop and closes the card. Passing the handler is the host's job to apply the change; the component does not change the map on its own.
- **Keyboard, Tab**: moves through the legend pills in order, then the stops that are buttons, then the decision buttons of an open card.
- **Keyboard, Enter or Space**: opens the focused stop's or route's card, or activates the focused decision button.
- **Keyboard, Esc**: closes the open card and returns focus to the element that opened it.
- **Opening a card with the keyboard**: focus moves into the card. On a waiting stop, focus lands on Approve. Otherwise it lands on the card's first control.
- Selecting a new stop or route while a card is open replaces the card; `on_select` fires once with the new target, not once with null first.
- Focus rings appear only for keyboard focus.

## Motion (functional)
- On first view, lines appear one after another in route order, then stops appear.
- When a route's marker moves on, it glides along its line to the next stop; the line behind the marker fills in as it passes.
- Each marker carries a small animated mark while its route is running; a waiting stop shows a looping pulse on its light.
- Pointing at a route or stop eases the emphasis in and the other routes fade back.
- Reduced motion requested: all of this stops. Markers jump to their new stop, lines appear at once, pulses are off.

## Accessibility
- Each stop is a button. Its accessible name reads as its label, whether it is an interchange, the routes that pass through it, and its state word. Example pattern: "Review, interchange, Planner and Coder routes, not reached yet".
- Each legend pill and each route is a button that reports whether its card is open (expanded state). Its name reads as the agent, its model, where its marker is, and how far it has come. Example pattern: "Coder route, <model name>, at Branch, 1 of 5 stations".
- A card has a dialog-like name taken from the stop or route it describes.
- Route lines, markers, and status lights are decorative and hidden from assistive technology. All information they carry is also present in the names and card text.
- A waiting stop's state is always spoken as a word, never by its light alone.
- Colour is never the only carrier of state: every state has a word in the card and in the accessible name.
- The map itself is not a single live region. State changes made by the host do not announce the whole map; the card, when open, is the place a person reads.
- Reduced motion is respected (see Motion).

## Responsive
- The map fills the width of its container. Columns spread apart up to a comfortable maximum distance, and extra width beyond that is left as margin.
- When the container is too narrow for the grid, the whole map scales down uniformly to fit. It never scrolls sideways.
- Stop names are placed in whichever of the eight positions around a stop is free: not on a route leaving the stop and not on another name. The requested side is used when free; otherwise the component tries the others in a fixed order.
- A route that passes a stop without stopping there is drawn through it and does not gain a stop.
- Two routes that run between the same pair of stops are drawn side by side, offset from each other, as on a transit map.
- Cards open below the thing clicked, or above it when there is no room below near the bottom of the viewport. They stay within the viewport width.
- The legend wraps onto several lines at narrow widths.
- At phone width there is no horizontal page scroll.

## Robustness rules
- Stops with no valid grid place are left out. Routes that refer to missing stop ids have those stops skipped, and a route with no valid stops is not drawn.
- Repeated stop ids: only the first is drawn.
- A route with an `at` value that is not one of its stops: the marker is not shown.
- A missing `color`: the palette assigns one, first route first.
- A stop with no `label`: its id is shown instead.

## Composition hints
Section with heading; legend as a row of toggle buttons; SVG or canvas for lines and markers, positioned from a grid; text labels with collision avoidance; card as a floating panel anchored to a target; status badge; model mark; keyboard focus management for dialogs; a reduced-motion check.

## Acceptance checks
1. Given a demo run with two routes that meet at a shared stop, the shared stop is drawn as an interchange with a ring for each route.
2. A route with `status "running"` and `at` set to its third stop shows its marker there; stops before the marker are passed and stops after are not reached.
3. A route with `status "idle"` shows no marker and is drawn faded; `status "done"` shows the whole route at full strength with no marker.
4. A stop with `status "waiting"` shows the waiting word in its card; activating it with the keyboard places focus on Approve when `on_approve` is supplied.
5. Approve calls `on_approve` with that stop and closes the card; Reject does the same with `on_reject`.
6. Without `on_approve` and `on_reject`, a waiting stop's card shows its state but no decision buttons.
7. Opening a route's card calls `on_select` with `{ route }`; closing it calls `on_select` with null.
8. Esc closes an open card and returns focus to the element that opened it.
9. A stop id listed twice is drawn once.
10. Two routes sharing the same pair of stops are drawn as two parallel lines, not one on top of the other.
11. At narrow widths the map scales down and the page has no horizontal scroll.
12. With reduced motion requested, a marker moves to its new stop without a glide.
13. Each stop's accessible name contains its label, its interchange status and its state word.
14. Dark theme applies when an ancestor carries the dark class, and switches without reload.

## Amendment: structure and demo

Layout archetype: one wide map section. A heading sits at the top with the legend beneath it as a single row. The map canvas fills the section below. One card at a time floats over the map.

Parts that must exist:
- Heading: the section's title.
- Legend: one pill per route, each with its colour mark, its name and a status mark. Pills wrap at narrow widths.
- Canvas: routes, stops, names, markers and status lights.
- Card: opens beside the clicked stop or route.

Gallery demo: a release run named "Ship v2" with six routes and about twenty stops, all our own names.
- Routes (agents): "Planner", "Coder", "Writer", "Researcher", "QA", "Support". Each has a model name of our own choosing and a logo placeholder.
- Routes and their markers (stop names are the demo's own): "Planner" at "Track", 2 of 7 stations; "Coder" at "Branch", 1 of 5; "Writer" at "Draft notes", 1 of 5; "Researcher" at "Read docs", 2 of 4; "QA" at "Review", 0 of 4; "Support" at "Proofread", 0 of 4. The card's position text and the marker must agree with the route's stop list; the station count in the card may be read as stops reached, and an implementer should count the same way throughout the component.
- Interchanges shown in the gallery: "Split work" (Planner, Coder and Writer); "Review" (Planner, Coder, Writer and QA); "Proofread" (Writer and Support); "Write fix" (Coder and Researcher); "Sign-off" (Planner and QA).
- Stops passed at rest: "Question", "Search", "Brief", "Split work".
- Stops with a train present at rest: "Read docs" (Researcher), "Branch" (Coder), "Track" (Planner), "Draft notes" (Writer).
- Stops not reached at rest: "Tests", "Write fix", "Screenshots", "Proofread", "Help article", "Translate", "Publish docs", "Review", "E2E tests", "Load test", "Staging", "Sign-off", "Production".
- No stop in the gallery carries a waiting or failed status at rest.

Visible at rest:
- Heading "Ship v2" with the six legend pills, each showing its route's status mark.
- Canvas with the routes, the markers at their current stops, the interchanges and the names placed clear of lines.
- No card open.
- Dark theme not forced; the demo follows the viewer's theme.

Other example groups on the source page are behind Pro and were not observed. Their content is not part of this spec; the behaviour they would show is covered by the waiting-stop rules above.

Acceptance checks (continued):
15. The gallery heading reads "Ship v2" and the legend has six pills in route order.
16. Each route's marker sits at the stop named in its accessible name, and the card's position text matches the marker.
17. A stop given `status "waiting"` shows the waiting word; with `on_approve` supplied, its card opens with Approve first in focus order.
18. A stop given `status "failed"` shows the failed word in its accessible name and no decision buttons.
19. The map shows no horizontal scroll at phone width; the legend wraps.
20. Route "Support" in the gallery shows its marker at "Proofread" with 0 of 4 stations counted, and its line is drawn at its running strength up to that stop.
