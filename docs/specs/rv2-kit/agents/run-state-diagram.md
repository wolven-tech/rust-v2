# Run State Diagram

Source item: affectUI Pro `components/agent-state-machine` (functional reference only; see README).

## Purpose
Draws one agent's run as a state diagram: each state is a card, each allowed move between states is a line, and every line carries a count of how many times the run took that move. Loops back to an earlier state show retries. The state the agent is in now is marked. A person can see which paths a run took, where it spent its time and where it is waiting for them to act, and can approve or reject a waiting step from the diagram itself.

## Data
| Field | Type | Meaning |
|---|---|---|
| `states` | State[] | Every state the agent can be in. The first entry is the start of the run. Order matters only for the start marker and for placing states that have no incoming move. |
| `transitions` | Transition[] | Every move the run may take. Moves that refer to a missing state, or that repeat an existing identity, are ignored. |
| `current` | string | Identity of the state the agent is in now. Controlled by the host; the component never advances it. |
| `agent` | Agent | Header identity: `name`, optional `model` name, optional `mark` (a small generated mark) and optional maker logo. |
| `title` | string, optional | Heading in place of the agent name. |
| `format_duration` | (ms: number) => string | Renders time spent in a state. Default: seconds below one minute, then minutes and seconds. |
| `on_approve` / `on_reject` | (state) => void | Supplied when waiting states can be answered. Their buttons appear only in the card of a waiting state the agent is in. |
| `on_select` | (selection: { state } or { transition } or null) => void | Fires when a state's card or a transition's card opens, and with `null` when the open card closes. |
| `class_name` | string, optional | Extra class on the root. |

State:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Stable identity. Transitions and `current` refer to it. |
| `label` | string | Short name, two or three words. |
| `kind` | `normal` / `waiting` / `error` / `final` | Default `normal`. `waiting`: a person must act. `error`: failure. `final`: terminal success. |
| `description` | string, optional | Sentence shown in the card. |
| `color` | string, optional | Accent for the state's icon. |
| `tools` | { name, logo? }[] | Tools the agent uses in this state. Shown by name in the card and as small tiles on the body. |
| `time_ms` | number, optional | Total time spent in this state so far. |
| `visits` | number, optional | How many times the run entered this state. |
| `col` / `row` | number, optional | Pin the state to a grid cell when automatic placement would cross another card. |

Transition:

| Field | Type | Meaning |
|---|---|---|
| `id` | string, optional | Identity. Repeated ids are ignored. |
| `from` / `to` | string | State ids. `from` equal to `to` is a retry loop. |
| `label` | string | Trigger, two or three words, for example a result or a condition. |
| `count` | number, optional | How many times the run took this move. |
| `detail` | string, optional | Longer explanation shown in the transition's card. |

## Anatomy
1. Header: agent mark, agent name (or `title`), and the model name with its maker logo. A subline summarises the run: the transition count and the current state with its status word.
2. Canvas: state cards placed on a grid of columns and rows. A start marker points at the first state.
3. State card, read top to bottom: state icon and label; kind word when not `normal`; visit count and time spent on the trailing side; description; tool tiles with a `+n` tile when there are more than the card can show.
4. Transition line: a directed line between two cards, labelled with its trigger and a count control at its midpoint. Forward moves run left to right. Backward moves run over the top or under the bottom of the row. A same-state move is drawn as a loop beside its state.
5. Count control: shows the number of times the move was taken. Activating it opens the transition card.
6. Final marker: a terminal state carries a terminal marker that becomes a success state once reached.
7. Expanded card: the state's or transition's full detail. For a waiting state the agent is in, it also holds the approve and reject actions.

## States
- `normal`, not reached: dimmed card; visit count shows zero; no time shown.
- `normal`, reached: full card with visit count and time spent.
- `current`: the card is visually emphasised; the agent's mark animates while it is current. Only one state is current at a time. A `current` value that matches no state leaves nothing highlighted and shows the header subline without a status word.
- `waiting`: distinct waiting treatment, repeating soft emphasis while it is current. Its card offers approve and reject only while the agent is in it. Outside that, the card shows its description and reads as a waiting step.
- `error`: distinct error treatment on the card and on lines leading into it.
- `final`, not reached: terminal marker without success treatment. `final`, reached: success treatment.
- Transition not taken: count shows zero; line drawn but not lit.
- Transition taken: count shows its value; line keeps a subtle trace.
- Transition being traversed: a single highlight moves once along the line from its source to its destination, then the count increments.
- Card expanded: the card lists the state's full text, its tools by name and its outgoing moves, and it takes keyboard focus.
- Empty diagram (no states): header only, with no canvas.

Transitions between states of this component occur only when the host changes `current` or the counts. The component never advances the run on its own.

## Interactions
- Pointer on a state card: opens that card. Pointer on a count control: opens the transition card. Activating the same item again closes it.
- Pointer hover over a state: brings its incoming and outgoing transitions forward and fades the rest. Leaving restores the full view.
- Enter or Space on a state or count control: opens or closes its card.
- Esc while a card is open: closes it from anywhere and returns focus to the control that opened it.
- Approve or reject in a waiting state's card: calls `on_approve` or `on_reject` with that state. The card then closes. The host decides what happens next and changes `current`.
- Tab moves through state cards and count controls in reading order, then through the open card's actions.
- Opening a card while another is open replaces it.

## Motion (functional)
- On first view, state cards settle into place, lines draw themselves from source to destination, and count values appear.
- When `current` moves along a transition, a single highlight moves once along that transition to the destination, and the destination's count increments by one.
- The current state has a subtle repeating emphasis, and the agent's mark animates while the agent is in it. A waiting state has a soft repeating emphasis.
- Hovering a state fades the non-related lines and cards; the fade is immediate on leave.
- Reduced motion requested: all of the above stop. Cards and counts change state directly with no highlight, count increment animation or emphasis animation.

## Accessibility
- The diagram is a list of states; each state and each count is a button with `aria-expanded`.
- A state's accessible name gives: its label, whether it is current, how many times it was entered and how long the agent has spent there.
- A count's accessible name gives its trigger, the source and destination and the count, for example "needs data: Planning to Calling tool, 2 times".
- A change of the current state is announced politely once, using the state's label. The header does not repeat the same wording on re-render.
- Opening a card with the keyboard moves focus into it. For a waiting state the first focus target is approve. Esc closes it and returns focus to the control that opened it.
- Lines, dots, the highlight and the emphasis animation are decorative and hidden from assistive technology. Each card lists its outgoing moves in text so no meaning relies on lines.
- Kind is always expressed as a word inside the accessible name, never by colour alone.
- A focus ring is shown for keyboard focus only.

## Responsive
- The canvas fills the container's width. Spare width widens the gaps between columns.
- When there is too little room the gaps narrow first. If the layout is still too wide, the whole diagram scales down to fit. It never scrolls sideways.
- Long labels end in an ellipsis; the full label is in the card. Right-to-left text runs in its own direction.
- Counts use thousands separators. Large counts on a card are abbreviated. Time values that are not numbers are omitted rather than shown as text.
- Cards with more than three tools show two tiles and a `+n` tile. When space is short, tiles give way first; time and visit count stay visible.
- A long single chain in one row scales down a great deal. Authors are expected to place such states on multiple rows.
- Backward lines run over the top of the canvas where nothing sits above their endpoints, otherwise under it. Pinned positions prevent a line from crossing a card.
- Cards open below the control that opened them, or above it when near the bottom of the viewport.
- Theme-aware: follows the host's light or dark setting through the document's dark marker.

## Composition hints
Card, status badge, count button, line layer, popover or dialog, tile group with overflow count, pulse or shimmer effect, duration formatter, number formatter, avatar-style agent mark.

## Acceptance checks
1. A state list of nine states with a start state placed first renders the start marker on the first state only.
2. Transitions that reference a missing state, or that repeat an identity, are not drawn and do not affect layout.
3. Setting `current` to a waiting state shows its waiting emphasis and enables its approve and reject actions in its card.
4. Activating approve calls `on_approve` with that state; activating reject calls `on_reject`; the card closes after either.
5. Changing `current` along a transition runs a single highlight along that transition and increments its count by one; a change to a non-adjacent state does not produce a light on an unrelated line.
6. A same-state transition is drawn as a loop and reads as a retry in its accessible name.
7. Enter on a state card opens it, focus moves into it, Esc closes it and focus returns to the state.
8. The accessible name of a count reads its trigger, its source, its destination and its count.
9. With reduced motion requested, no highlight, count increment animation or emphasis animation runs and state changes are immediate.
10. At phone width the diagram scales down to fit and the page has no horizontal overflow.
11. A card with four tools shows two tiles and a `+2` tile; the time and visit count remain visible.
12. Hovering a state fades lines that do not touch it, and the faded lines return on leave.

## Amendment: structure and demo

**Archetype: left-to-right state flow with back-loops.** The canvas is a row-based flow. Forward transitions run left to right across columns. Retries and returns to an earlier state use over-the-top or under-the-row routes. Header sits above the canvas.

**Parts that must exist**
- Header: agent mark, agent name and model with maker logo, and a subline with transition count and current state status.
- Canvas: state cards in columns, with transition lines and count controls.
- State card: icon and label, visit count and time, description, tool tiles.
- Transition card: trigger, count, detail, source and destination.
- Waiting action area: approve and reject, shown only inside the card of a waiting state the agent is in.

**Gallery demo (our own states and data)**: one agent, a coding helper named Atlas on a model called Nova 5. Ten states:
- Plan (start, current, visited once, time spent on the first step).
- Recall notes (visited once).
- Call search tool (visited zero times).
- Wait for reviewer (kind waiting, visited zero times).
- Delegate (visited zero times).
- Read results (visited zero times).
- Run checks (visited zero times).
- Fix failure (kind error, visited zero times).
- Write summary (visited zero times).
- Finish (kind final, visited zero times).

Transitions (all counts at rest except the first):
- Plan to Recall notes, labelled "recall", count one, taken.
- Recall notes to Plan, "not enough", count zero (back-loop over the top).
- Plan to Call search tool, "needs data", count zero.
- Call search tool to Call search tool, "retry", count zero (loop).
- Call search tool to Read results, "tool result", count zero.
- Read results to Plan, "not enough", count zero (back-loop).
- Plan to Wait for reviewer, "needs approval", count zero.
- Wait for reviewer to Call search tool, "approved", count zero.
- Plan to Delegate, "too big alone", count zero.
- Delegate to Read results, "subtask report", count zero.
- Read results to Run checks, "code changed", count zero.
- Run checks to Fix failure, "failing", count zero.
- Fix failure to Run checks, "patched", count zero.
- Run checks to Write summary, "all green", count zero.
- Read results to Write summary, "has the answer", count zero.
- Write summary to Finish, "sent", count zero.

Visible at rest: the header subline showing the transition count and that Plan is current; Plan marked current; Recall notes with one visit; the count control on the Plan to Recall notes line reading one; every other state dimmed as not reached, with zero counts.

**Acceptance checks (continued)**
13. The gallery shows exactly one current state, Plan, and its start marker.
14. Recall notes reads one visit and the Plan to Recall notes count reads one; all other counts read zero.
15. Wait for reviewer, Fix failure and Finish are announced by kind in their accessible names.
16. Activating the Plan to Recall notes count opens its transition card with the trigger "recall" and count one.
17. Setting `current` to Wait for reviewer in the gallery shows the approve and reject actions inside its card once the card is opened.
18. The two back-loops (Recall notes to Plan and Read results to Plan) route over the top of the canvas and do not cross any state card.
19. The gallery at phone width scales the diagram to fit with no horizontal page overflow.
