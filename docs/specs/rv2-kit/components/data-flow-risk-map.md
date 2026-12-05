# Data Flow Risk Map

Source item: affectUI Pro `components/threat-model` (functional reference only; see README).

## Purpose
A data-flow diagram of one agent and everything it exchanges data with. People outside the agent's own infrastructure sit on the left, the agent and its stores sit in the middle, and outside services sit on the right. Each connector is a flow that says what it carries, whether it is encrypted, and whether personal data crosses it unredacted. Risky flows are marked on the diagram and explained in place, with a fix and a way to record that the fix is done. Used in security and privacy reviews of an agent.

Not for the steps of one run over time (use a timing or waterfall component), nor for which tools an agent can reach (use a tool graph), nor for policy checks.

## Data
| Field | Type | Meaning |
|---|---|---|
| `name` | string | What is modelled. Names the diagram for assistive tech. |
| `nodes` | Node[] | Parties and stores on a grid. |
| `boundaries` | Boundary[] | Trust boundaries drawn as quiet regions around groups of nodes. |
| `flows` | Flow[] | Directed connectors between two nodes. |
| `trace` | string[] | Flow ids in the order one request takes them. Default: every flow in declaration order. |
| `pace` | number | Interval per flow while tracing. Clamped to a sensible range; the default sits inside it. |
| `on_resolve` | (flow_id: string) => void | Fires when a person marks a risk fixed. The host applies the change. |
| `class_name` | string, optional | Extra class on the root, so the host can set the colour variables. |

Node:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Identity; flows refer to it. |
| `name` | string | Display name. |
| `detail` | string, optional | Line under the name. |
| `kind` | `"person" \| "agent" \| "service" \| "store"` | Selects the tile at the leading edge. |
| `col`, `row` | number | Grid position. Halves are allowed. |
| `photo` | url, optional | For a person. Without it, the tile shows the first letter of the name. |
| `logo` | url or mark, optional | For a service or store. |
| `color` | string, optional | Accent for an agent's mark. |
| `tags` | string[], optional | Up to three short facts, such as a region or a compliance scope. |

Node footer, derived by the component: a personal-data marker when any incoming or outgoing flow carries personal data; a count of flows touching the node; or, when any flow touching it has an open risk, the highest open risk tone and its count instead of the flow count.

Boundary: `{ id, label, nodes: node_id[] }`. A flow whose ends sit in different boundaries crosses them, and its card says so.

Flow:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Identity; used by `trace`. |
| `from`, `to` | node id | Direction. The route always reads sender to receiver. |
| `label` | string | What the flow is, shown as a tooltip. |
| `data` | `"pii" \| "secret" \| "internal" \| "public"` | Classification of what travels. Default `internal`. |
| `encrypted` | boolean, optional | Adds a lock to the flow's marker. |
| `redacted` | boolean, optional | Personal data has been removed before sending. |
| `risk` | `{ level: "high" \| "medium", title, fix? }`, optional | Turns the marker to the matching risk tone and shows the risk in the card. |

## Anatomy
1. Diagram region: the whole canvas, no frame of its own beyond the page.
2. Boundary regions: quiet filled areas behind their nodes, each with its label as a tag at the top edge.
3. Node cards: cards on the grid, raised above the boundary regions. Each has, from left to right, a tile, then name and detail stacked. Along the bottom edge sits a footer row with tags, then the personal-data marker or risk count, then the flow count.
4. Flow connectors: connectors with a port at each end. Each connector carries a filled square at its midpoint. The square shows a lock when encrypted, a warning mark when it carries a risk, and a plain mark otherwise. The square's tone follows the risk level: high or medium, or neutral when there is no risk.
5. Flow tooltip: the flow's label, shown on hover or focus of the square.
6. Info card: opens below a node card or from a flow square. Described under States.

### Node card info card
Opens below the node. Contents, in order:
- Heading: the node name and its kind.
- Boundary line: which boundary the node sits in, or none.
- Personal-data line, when applicable.
- Facts: the node's tags.
- A list of every flow in and out, each row operable to open that flow's card.

### Flow info card
Opens below the flow's square. Contents, in order:
- Heading: the flow's label, plus a classification badge for its data type when not `internal`.
- Route: sender then receiver, read in that order.
- Boundary line: the boundaries crossed, or that the flow stays inside one boundary.
- Transit: encrypted or not.
- Personal data: sent as is, or redacted.
- Risk block, when present: title, fix text, and a control to mark the risk fixed. The block is shown in the risk tone.

## States
- **Resting:** all nodes, boundaries, flows and squares visible. No card open. No flow highlighted.
- **Tracing:** a single trace marker moves along the connectors in the order given by `trace`, one connector at a time, and then repeats from the start. The connector and its ports take on emphasis while the marker crosses them. The square of the flow being traced is the one announced.
- **Risk flow in trace:** the marker, the connector, and the arrival fill take the risk tone. The sending agent's mark gives a brief emphasis.
- **Card open (node):** node card open; its flows are listed. Other cards are closed.
- **Card open (flow):** flow card open. Tracing holds while any card is open, and resumes when all cards close.
- **Risk open:** the risk block shows the title and fix. Marking fixed moves the risk to a fixed state (see below).
- **Risk fixed:** the risk block shows a fixed state and no longer asks for action. The square and connector drop to the neutral tone. Node footers recount open risks. The card stays open with focus kept inside it.
- **No risks:** no risk tone anywhere; the footers show flow counts only.
- **Empty `trace`:** falls back to every flow in declaration order.
- **Single node or no flows:** a node card with no flows shows the empty list line.

Transitions: opening a card closes any other open card. Scrolling the page closes an open card.

## Interactions
- **Pointer, node card:** toggles its info card.
- **Pointer, flow square:** toggles the flow's info card.
- **Pointer, flow square hover or focus:** shows the flow label tooltip.
- **Pointer, flow row inside a node card:** opens that flow's card.
- **Pointer, Mark fixed:** marks the risk fixed and calls `on_resolve` with the flow id.
- **Pointer outside an open card:** closes it.
- **Keyboard, Tab:** visits node cards first, then flow squares, in reading order. Tab inside an open card reaches its rows and controls.
- **Keyboard, Enter or Space on a node card:** opens its card. Focus stays on the card.
- **Keyboard, Enter or Space on a flow square:** opens the flow card. Focus moves into the card so Tab reaches its controls next.
- **Keyboard, Esc:** closes the open card and returns focus to the card or square that opened it.
- **Keyboard, Enter or Space on Mark fixed:** same as pointer.

Mark fixed is an action on the risk. It is not a navigation. After it runs, focus stays where it was.

## Motion (functional)
- While tracing, a light moves along one connector at a time in trace order. The light is brightest at its leading end and fades behind it. The connector and its two ports firm up while the light crosses them.
- As the light arrives at a node card, a fill passes once across that card, entering from the side the connector arrives at and leaving from the far side.
- On a risky flow, the light, the connector and the fill take the risk tone. The sending agent's mark gives one brief emphasis per risky flow.
- Opening and closing cards does not depend on motion for meaning.
- With reduced motion requested, tracing, light, fill and emphasis do not run. Squares still show every risk.

## Accessibility
- The diagram is a named figure whose name comes from `name`.
- Every flow square is a button. Its accessible name states what travels, the sender, the receiver, and the risk when present, e.g. the data classification, the route, and the risk title.
- Every node card is a button. Its accessible name states the node's name, its kind, how many flows touch it, and its open risks.
- Info cards are dialogs labelled with the card's heading (the node name or the flow label).
- A polite live region announces which flow is being traced and whether it carries a risk. The region is not visually shown.
- Focus rings show for keyboard focus only.
- Risk tone is never the only signal. Every risky flow shows a warning mark and a risk title in text.
- Names in right-to-left scripts keep their own direction. Routes always read sender to receiver, including in right-to-left layouts.
- When tracing holds because a card is open, the live region says so.

## Responsive
- The diagram is drawn at its own natural size and scaled down to fit the available width. It never scales above natural size.
- Below a minimum scale, the diagram scrolls horizontally inside its own container, with an edge fade on the side that has more content. The page itself never scrolls sideways because of the diagram.
- An open card closes when the diagram scrolls, so it never floats over the wrong node.
- Cards keep their text readable at the minimum scale through their own wrapping; the diagram does not shrink its text below that scale.
- Dark mode: follows an ancestor's dark setting (a dark class or a dark data attribute on the root element).

## Composition hints
Card, tile with initial or image, boundary region with tag, connector with ports, midpoint marker with icon, tooltip, dialog, badge, button, tag list, live region, scrollable container with edge fade.

## Acceptance checks
1. With four nodes and two flows, the diagram renders each node card at its grid position, with boundaries drawn behind their nodes and labelled.
2. A flow crossing two boundaries has a card that names both boundaries in its boundary line.
3. Clicking a risky flow's square opens its card showing route, boundary, transit, personal data and the risk title and fix.
4. Clicking Mark fixed calls `on_resolve` once with that flow's id; the square changes from the risk tone to neutral; the node footers' open-risk counts decrease.
5. With `trace` set to three flow ids, tracing moves the light along those flows in that order and then repeats; flows not in `trace` are not traced.
6. Tracing pauses while a card is open and resumes after it closes.
7. Tab reaches node cards before flow squares; Enter on a flow square opens its card with focus inside it; Esc closes it and returns focus to the square.
8. A flow square's accessible name includes the route and the risk title when a risk exists.
9. A node card's footer shows a personal-data marker when an incident flow carries `data: "pii"`, and the card's accessible name states its open risk count.
10. With reduced motion requested, no light, fill or emphasis runs, and every risky flow still shows its warning mark.
11. At phone width the page has no horizontal overflow; the diagram scrolls inside its own container below the minimum scale, and an open card closes when it scrolls.
12. A route whose sender is on the right of the page still reads sender to receiver in the flow card.
