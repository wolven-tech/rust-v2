# Tool Call Network

Source item: affectUI Pro `components/agent-graph` (functional reference only; see README).

## Purpose
Presents agents, the tools they invoke, and the person they report to as a single live graph. Every invocation travels down its link and its reply travels back, so a viewer can tell which agent is occupied, which tool is being used, which link is busy, and which node is blocked on the person or has broken.

## Data
- `entities`: `{ id, name, node_role: "agent" | "tool" | "user", compact_label?, glyph?, summary_line?, condition?: "idle" | "working" | "waiting" | "error" | "done", activity?, spend?, is_centre? }[]`. Send the complete list on every update; ids keep a node where it is, and unseen ids add a node.
  - `activity`: what the node is doing at this moment, shown on its card.
  - `summary_line`: a model or tool description placed under the name.
  - `is_centre`: pins that agent to the middle; without it the first agent is used.
- `exchanges`: `{ id, from_id, to_id, sent_at, result?: "pending" | "ok" | "error", caption?, latency? }[]`, the recent ones, newest last. A new `id` launches a pulse from `from_id` toward `to_id`. Setting `result` to `"ok"` returns the reply in the success style; `"error"` returns it in the failure style and flashes the link. An exchange keeps its `id` when its result changes. Exchanges create whatever links they need.
- `links`: `[from_id, to_id][]`, links that exist before any exchange happens.
- `clock_now?`: the reference time used for per-minute counts and link activity. Defaults to the current time, refreshed each second.
- `on_focus_node(entity | null)`: fired when a node's card opens or closes.
- `box_height?`: an explicit height. Default is derived from the width, taller when the width is small.
- `format_spend(amount) => string`.
- `heading`: string, default "Agent graph".
- `extra_class?`

Keep the graph to a few agents and roughly a dozen outer nodes.

## Anatomy
From top to bottom:
1. Header bar: the heading, counts (agents, tools, exchanges per minute), and total spend. A "needs you" chip or a "failed" chip appears when any node is waiting or in error.
2. Canvas: nodes arranged on two concentric rings. The inner ring holds agents, with the centre agent in the middle. The outer ring holds tools and the user, each sitting on the side that faces the agents it talks to. Each node displays its glyph or initials, its name, and its summary line when space allows.
3. Links: a thin, plain line for each linked pair, drawn with one right-angle bend. Links that leave the same side of a node run parallel and are ordered so they never cross.
4. Node card: opens when a node is activated. It shows name, role, a condition badge, `activity`, a few of the node's most recent exchanges (each with its target and duration), and spend. It closes through its close control or Escape.

## States
- Node `idle`: at rest.
- Node `working`: a slow, breathing ring.
- Node `waiting`: attention styling with a sweeping highlight and a thin moving outline; a clock badge and the text "Needs you".
- Node `error`: critical styling with the same shape as waiting; an exclamation badge and a text line.
- Node `done`: at rest, marked as complete.
- Link: idle (plain) or carrying traffic (a moving pulse). A busy link gets thicker as its recent exchange count rises.
- Exchange: pending (outbound pulse), ok (return pulse), error (critical return pulse plus a link flash).
- Card: closed or open.
- Chips: visible while any node is waiting or in error. What activating a chip does is not specified by the reference.

## Interactions
- Activating a node opens its card. Activating a different node switches the card to that node. The close control or Escape closes the card and calls `on_focus_node(null)`.
- Keyboard: Tab moves across nodes and chips. The focused node highlights its neighbourhood (its links and the nodes they reach).
- Enter or Space on a node opens or closes its card.
- Escape closes the card and moves focus back to its node.
- Touch: a tap does what a click does.
- Hover over a link or a node: not specified by the reference; the clean room may omit it.

## Motion (functional)
- On first draw, the centre agent appears first, then the remaining agents, then the outer-ring tools. Each link extends toward the node it reaches.
- Each exchange sends a short streak along its link that fades behind it, with a soft glow. Request, reply, waiting-on-user, and error each carry a distinct glow. The receiving node ripples once.
- Working agents breathe slowly; waiting agents breathe a little faster in the attention style.
- When nodes arrive or leave, every node settles into its new place with a springy motion. A new tool slides out of the agent it connects to. A departing node shrinks while its link retracts.
- Animation runs only while the component is visible on screen and the tab is in focus.
- Reduced motion: nodes do not glide and pulses do not travel; instead each exchange lights up its link.

## Accessibility
- Each node is a button whose label combines its name, role, condition, activity, and the number of exchanges in the last minute. `aria-expanded` reports whether each node's card is showing.
- The card is a dialog. Its close control receives focus on open, and Escape dismisses it.
- A visually hidden list restates the graph: each node's condition, the agents or tools it contacted and how frequently over the last minute, and its spend.
- Chip updates for "needs you" and "failed" are pushed through a polite announcement area.
- Condition is never shown by colour or motion alone: waiting and error nodes also carry a badge and a text line under the name.

## Responsive
- Layout is computed from the measured width. Ring radii, node sizes, and label room scale together.
- When the container is narrow: the graph is taller than it is wide, nodes are smaller, labels are compact, the summary line is dropped, and the detail card anchors to the lower edge of the graph.
- Labels and the outer ring stay inside the panel, and the graph never requires horizontal scrolling at phone width.
- Light and dark themes are supported through an ancestor `dark` class or `data-theme="dark"`.

## Composition hints
Container card (header and panel), canvas with absolutely positioned nodes over an SVG link layer, badge (condition), chip (waiting and error counts), dialog (node card), polite live region, visually hidden table (text equivalent), glyph or initials avatar, a single animation loop that writes positions straight to the DOM.

## Acceptance checks
1. Each node sits at its ring position and shows its name, role, and condition; the entity marked `is_centre` sits in the middle.
2. A new exchange id produces one pulse from `from_id` to `to_id`; the same id later set to `result: "ok"` produces a return pulse in the success style.
3. An exchange with `result: "error"` returns a critical pulse and flashes its link.
4. A node in `waiting` shows the "Needs you" text and a badge; a node in `error` shows the failure text and a badge.
5. Activating a node opens a card listing its recent exchanges and spend; Escape closes it and returns focus to the node.
6. Tab visits nodes and chips in order; the focused node highlights its neighbourhood.
7. The text list includes every node with its condition and its exchange count for the last minute.
8. A change to waiting or error is announced through the polite live region.
9. Removing a node moves the remaining nodes into place and shrinks the removed one away.
10. With reduced motion on, no node moves and each exchange lights its link without a travelling pulse.

## Amendment: structure and demo

**Archetype: radial node-link graph.** A centre agent sits in the middle, with the other agents on an inner ring. Tools and the user sit on an outer ring, each placed on the side that faces the agents it talks to. Links are plain lines with at most one right-angle bend. The header bar carries the title, counts, total spend and status chips.

**Parts that must exist**
- Header bar: heading; counts of agents, tools and exchanges in the last minute; total spend; a "Needs you" chip and a "Failed" chip, each shown only while a node is in that condition.
- Canvas: node buttons on the two rings, a link layer, and exchange markers travelling along links.
- Node card (dialog): name, role, condition badge, activity line, the node's most recent exchanges with target and duration, spend, and a close control.
- Visually hidden text list restating every node.

**Gallery demo counts**
- 4 agents: Orchestrator in the centre; Researcher, Analyst and Coder on the inner ring.
- 7 outer nodes: six tools (Web search, Notion, Database, Calendar, GitHub, Slack) and one user node, You.
- 10 links: Orchestrator to each of the three inner agents and to You; Researcher to Web search and Notion; Analyst to Database and Calendar; Coder to GitHub and Slack. Each outer node has exactly one link.
- 5 exchanges in the last minute; one is still pending and one came back as an error.

**Visible at rest**
- Analyst in the waiting condition, with the "Needs you" badge and text line.
- Database in the error condition, with the failure badge and text line.
- Orchestrator and Researcher in the working condition; Coder and Calendar idle; Slack done.
- Header chips reading "Needs you 1" and "Failed 1".
- The Orchestrator-to-Researcher link marked as carrying traffic.

**Acceptance checks (continued)**
11. Orchestrator is the centred node; the three inner agents are on the inner ring; the six tools and You are on the outer ring; the text list names all 11 nodes.
12. The header chips read "Needs you 1" and "Failed 1" at rest; activating a chip opens the card of the first node in that condition.
13. Every link has at most one right-angle bend, and no two links leaving the same side of a node cross.
14. Each outer node has exactly one link, and no outer node links to another outer node.
15. Analyst's card lists its recent exchanges with target and duration, and its waiting condition text is inside its accessible name.

## Amendment 9: dark theme and narrow widths

**Replaces:** none. Checks 1 to 15 stand. The Responsive line "the graph never requires horizontal scrolling at phone width" stays. The visually hidden text list is never the visible result at phone width: the canvas stays.

**Narrow width (390):**
- The canvas keeps the two-ring layout and its link layer. Nothing is replaced by a stacked list.
- The canvas height grows with the measured width so both rings fit inside it. Ring radii, node sizes and label room are computed from that width.
- Labels stay inside the canvas. A label that would pass the canvas edge is moved inside it, and no label sits over another node.
- Each link keeps at most one right-angle bend at phone width.
- Header chips wrap onto a second row when the header has no room; they do not shrink the canvas below its minimum size.
- The node card opens as a sheet at the lower edge of the panel. It scrolls inside itself, and the activated node stays visible above its top edge.

**Dark theme:**
- Node surfaces, node borders, glyph badges, condition badges (waiting, error, done), link lines, exchange pulses and the centre glow take tokens with dark-theme values.
- The idle link stays distinguishable from the canvas background in dark.
- Each exchange kind (request, reply, waiting on the person, error) has its own glow token and its own line or shape, so the four kinds differ without hue alone.
- The attention and critical tokens meet text contrast for the condition text lines in dark.

**Acceptance checks (continued)**
16. At 390 the canvas draws both rings and one link path per linked pair. No stacked list replaces the canvas, and the visually hidden text list is still present.
17. At 390 every node glyph and label sits inside the canvas bounds.
18. At 390 the canvas is taller than it is wide, and its ring radii and node sizes are smaller than at wide width.
19. At 390 a node card opens as a sheet inside the panel, scrolls within itself, and leaves the activated node visible above its top edge.
20. In the dark theme, the link layer, node borders and condition badges resolve to tokens with dark-theme values, and the idle link stays distinguishable from the canvas background.
21. In the dark theme, request, reply, waiting and error glows differ by line or shape as well as hue.

## Amendment 10: legend and narrow rest state

**Replaces:** none. Every Amendment 9 line stands. This amendment extends the Amendment 9 dark-theme bullet on exchange kinds (own glow token and own line or shape) to the legend marks below. The legend sits outside the canvas, so the Amendment 9 rule that the canvas height grows with the measured width is unchanged.

**Legend (a part that must exist)**
- Placement: one row below the canvas, inside the panel. In DOM and reading order it follows the canvas and precedes the node card. It is never drawn over the canvas.
- Entries, in this order: Request, Reply, Needs you, Failed. All four are present at rest and at every width, whether or not that kind has traffic in the last minute.
- Marks: each mark is the pulse shape and token of its kind, so the legend and the canvas share one definition.
  - `request`: a solid round mark in the request accent token, with the request glow.
  - `reply`: a round ring with no fill and a stroke in the success token, with the reply glow.
  - `waiting` (labelled Needs you): a solid square turned 45 degrees, in the attention token, with the waiting glow.
  - `error` (labelled Failed): a solid square with slightly rounded corners, in the critical token, with the error glow.
  - Each mark is the size of the pulse of its kind and carries the same `data-kind` value as that pulse.
- Labels take the text style of the header counts. Each label is plain text in the DOM. Marks are hidden from assistive technology.
- The legend is a list of four items with the accessible name "Exchange kinds".
- The label "Needs you" uses the same words as the header chip, so the chip and the legend entry read as one term.

**Behaviour**
- At 1280: the four entries share one row, marks before labels, left-aligned, with a gap between entries. The row does not wrap.
- At 390: entries wrap onto a further row only when the panel's inner width cannot hold the next entry. A mark stays on the line of its own label. No label breaks mid-word. The legend never scrolls horizontally.
- At 390 with a node card open: the legend stays above the card's top edge. The card keeps its Amendment 9 sheet behaviour.
- Reduced motion: the legend is static; nothing in it animates.
- Dark theme: each mark takes the dark-theme value of its pulse token, and the four marks stay distinguishable by shape alone.

**Acceptance checks (continued)**
22. The legend follows the canvas and precedes the node card in DOM order, and lists Request, Reply, Needs you, Failed in that order with no exchange in flight.
23. Each legend mark has the same `data-kind` value as the pulse of its kind, so one shape rule styles both.
24. At 1280 the four entries share one row. At 390 the legend has no horizontal scroll, no label is cut or broken mid-word, and each mark stays on its label's line (390 screenshot plus SSR class check).
25. At 390 with a node card open, the legend's bottom edge sits above the card's top edge.
26. The four legend labels are present as text in the markup, and the marks are hidden from assistive technology.
27. In the dark theme, each legend mark resolves to the same token as its pulse, and the four marks differ by shape (dark screenshot at 1280).
