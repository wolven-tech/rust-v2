# Task Relay Playback
Source item: affectUI Pro `components/handoff-relay` (functional reference only; see README).

## Purpose
Shows one task passing from agent to agent as a run unfolds: which agent holds the task now, what each step cost, and the order in which the task changed hands. Can replay a finished run step by step with pause and restart, or follow a live run driven by the host's own clock. Used in a run view or a demo where a person needs to watch the chain rather than read a trace.

## Data
| Field | Type | Meaning |
|---|---|---|
| `agents` | RelayAgent[] | Agents in the order the task travels. The first agent holds the task at the start. |
| `events` | RelayEvent[] | Everything that happened in the run. The host may supply them unsorted; the component orders them by `at`. |
| `task` | string, optional | What the run is about. Shown muted beneath the title. |
| `title` | string | Heading on the frame. Default: "Task Relay Playback". |
| `time` | number, optional | Elapsed run time in milliseconds, supplied by the host. When given, the component has no clock of its own and shows no controls. |
| `autoPlay` | boolean | Starts playback on mount when no `time` is given. Default: true. |
| `speed` | number | Playback rate multiplier. Default: 1. |
| `format_cost` | (amount: number) => string | Renders the run total and each step's cost. Default: dollar amount with two decimal places, and values under one cent shown as a less-than figure. |
| `on_handoff` | (from, to) => void, optional | Fires when the task moves to another agent during playback. |
| `on_finish` | () => void, optional | Fires when playback reaches the final event during playback. |
| `class_name` | string, optional | Extra class on the root. |

Agent (`RelayAgent`):

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Identity; stable across updates. The agent's identity mark is derived from it. |
| `name` | string | Display name. |
| `role` | string, optional | Second line under the name. |
| `model` | string, optional | Model tag shown on the agent's card and in its accessible name. |
| `doing` | string, optional | What the footer says while this agent holds the task. Defaults to its most recent step text. |
| `color` | string, optional | Accent for this agent. Defaults follow the agent's position in the chain. A single agent takes the first default. |

Event (`RelayEvent`):

| Field | Type | Meaning |
|---|---|---|
| `at` | number | Milliseconds from the start of the run. Not a wall-clock timestamp. The last event's time is the length of the replay. |
| `agent` | string | Id of the agent that performed the step. |
| `text` | string | The log line. |
| `to` | string, optional | Id of the agent receiving the task. Makes this event a handoff. |
| `end` | "approved" \| "failed", optional | Ends the run at this event. Its text is shown in the result colour in the log and in the footer. |
| `note` | string, optional | Secondary text on the log line. |
| `logo` | ReactNode, optional | Logo of the tool used in this step, shown on a small light tile. Without it the line shows its agent's identity mark. |
| `logo_fill` | boolean, optional | The logo is a square of its own and fills its tile edge to edge. |
| `cost` | number, optional | What this step cost. Summed into the run total. |

## Anatomy
1. Header: the title on the leading side; the total run cost and the elapsed time on the trailing side. The task line sits under the title, muted.
2. Agent lane: one tile per agent, in chain order. Each tile shows the identity mark, name, role and model tag, and a state marker. Links between consecutive agents are drawn along the lane.
3. Handoff line: the connector from the current holder to the next agent. It fills in as the task moves.
4. Log: a list of recent lines of the run, newest at the bottom. Each line shows the agent or action text, an elapsed time, an optional note, the step's logo or mark, and its cost when given. Handoff lines read as "from to to" in text.
5. Footer: the current holder's name and the `doing` text in a single line, with the run result when the run has ended.
6. Control row: Restart, and Pause / Resume while the run is live; Replay in place of Pause once the run has ended. Absent when `time` is supplied by the host.
7. Agent card: a popup opened from an agent tile. Shows the agent's name, role, model, its steps in this run, the cost of its steps, and a "Jump to" action for the moment it received the task.

## States
- **Idle at start:** the first agent holds the task; the log is empty or shows only the run-start line; the footer shows the first agent's holding text; the elapsed time is zero.
- **Playing:** the clock advances at `speed`; new log lines arrive as their `at` passes; the footer follows the current holder.
- **Paused:** the clock stops; the control reads Resume; all continuous motion rests.
- **Handoff in progress:** the connector to the receiving agent fills; the receiving agent becomes the holder once the line completes.
- **Holding:** the current holder's tile is marked as holding the task; other agents are marked as waiting. Agents that already held the task and handed it on are marked as done.
- **Finished, approved:** the result text shows the approval; the holder's tile is marked done; the control row offers Replay.
- **Finished, failed:** as finished-approved, with failure emphasis in place of approval.
- **Ended run replayed:** the clock returns to zero; the log clears; the task returns to the first agent.
- **Host-driven:** `time` is set; the component renders the state at that time and shows no controls. Moving `time` backwards removes later log lines and returns handoffs that have not yet happened to their waiting state.
- **Empty agents:** no lane is drawn; the header and an empty log remain.
- **Single agent:** the lane shows one tile and no connectors; handoffs are not possible.

## Interactions
- **Pointer, agent tile:** opens its card. Activating the same tile again closes it.
- **Pointer, Pause / Resume:** toggles playback.
- **Pointer, Restart:** returns to the start and holds the first agent.
- **Pointer, Replay:** after the run has ended, restarts it from the beginning.
- **Pointer, Jump to (in an agent card):** moves playback to the moment that agent received the task, closes the card, and leaves playback paused.
- **Pointer, outside an open card:** closes it.
- **Keyboard, Tab:** moves through the agent tiles as a single tab stop group, then the log, then Restart and Pause / Resume or Replay.
- **Keyboard, ArrowLeft / ArrowRight:** moves focus between agent tiles.
- **Keyboard, Home / End:** focus goes to the first or last agent tile.
- **Keyboard, Enter or Space on an agent tile:** opens its card with focus on the card's close action.
- **Keyboard, Enter or Space on Jump to:** as the pointer action.
- **Keyboard, Esc:** closes the card and returns focus to its agent tile.
- **Keyboard, arrow keys inside the log:** scroll the log line by line.

## Motion (functional)
- An agent's card appears with a short fade and small lift from its tile. It opens above the tile when there is not room below.
- When the task moves, a light trail draws along the connector from the sender to the receiver, then the receiver's tile takes the holder treatment.
- Between handoffs, short light pulses run along previously completed connectors, staggered so they do not move in unison; they rest while paused.
- The current holder's identity mark carries a gentle ambient motion, and its name carries a slow highlight. Waiting agents settle back slightly.
- New log lines rise in from below and the log glides to keep the newest line visible.
- The result badge appears as a small emphasis at the end of the run.
- With reduced motion requested, all of the above apply instantly: connectors fill without trails, pulses and waves are off, and log lines appear without gliding.

## Accessibility
- The agent lane is a group of buttons, one per agent. Each button's accessible name includes the agent's name, role, model when given, and its state word: holding, waiting or done.
- The agent card is a modal dialog; it reports its open state on the tile through a disclosure attribute. Focus moves into the card on open and returns to the tile on close.
- The log is a list. Handoff lines are read as "from [sender] to [receiver]" rather than by the arrow character.
- Who holds the task changes and the run result are announced politely through a live region. Lines appearing in the log are not announced one by one during playback.
- The elapsed time and cost figures are readable text; the cost total is announced only when the run ends or is paused.
- Playback controls state their action: "Pause" or "Resume", "Restart", "Replay".
- Colour is never the only carrier of state: holding, waiting, done, approved and failed each have a word or symbol.
- All interactive elements have a visible focus indicator that is not clipped by the lane's scroll container.

## Responsive
- The component adapts to the width of its host, not the viewport.
- Below a narrow container width, the task line beside the title moves to its own row beneath the title.
- Many agents scroll sideways inside the lane; each agent tile keeps a minimum width so its name stays readable. The lane never causes page-level horizontal scroll.
- The log and footer have fixed heights measured in line counts: the log keeps a fixed number of recent lines and the footer one line. Nothing below the component shifts while it plays.
- Agent cards stay within the component's bounds; at narrow widths they take the full width of the frame.
- Dark appearance follows the host: it switches when an ancestor carries the dark marker (class or data attribute).

## Composition hints
Card or frame for the root; header with title and metric slots; horizontal scroll container for the lane; buttons with a disclosure state for agents; list with a live region for the log; modal dialog for the card; progress or timeline connector drawn between tiles; icon set for playback controls; currency formatter; identity-mark generator seeded from the agent id; reduced-motion preference.

## Acceptance checks
1. With `autoPlay` on and no `time`, the holder moves from the first agent to the next when the clock reaches that handoff's `at`, and `on_handoff` fires with the sender and receiver ids.
2. Pause stops the clock: the elapsed time and the log do not change while paused. Resume continues from the same point.
3. Restart returns the holder to the first agent, clears the log and sets elapsed time to zero.
4. The run total cost equals the sum of all event costs whose `at` has passed; it is formatted with `format_cost`.
5. An event with `end: "failed"` shows the failure result in the log and footer, the control row offers Replay, and `on_finish` fires once.
6. Supplying `time` renders the state at that time with no controls; changing `time` backwards removes log lines that are now in the future.
7. Tab order visits the agent group once, then the log, then the controls. ArrowRight from one agent focuses the next; Home and End reach the first and last.
8. Enter on an agent opens its card with focus on close; Esc closes it and returns focus to that agent.
9. Jump to from an agent card places playback at that agent's receive moment and leaves it paused.
10. The agent button's accessible name includes its name, role, model and state word.
11. Handoff log lines are read as "from X to Y" by assistive technology.
12. With reduced motion requested, a handoff completes without trail or pulse animation and the final state matches the animated one.
13. At phone width there is no horizontal page scroll; the agent lane scrolls inside its own container and each tile keeps a readable name.
14. Log and footer heights do not change as lines arrive: the layout below the component does not move during playback.

## Amendment: structure and demo

Layout archetype: a single framed panel. A header row holds the title and the run totals. Beneath it sits the agent lane, a row of four agent tiles with connectors between them. Below the lane, a two-part area: the log on the leading side and the footer with the holder's status beneath it. The control row sits at the bottom edge of the frame.

Parts that must exist:
- Header: title, muted task line, total cost, elapsed time.
- Agent lane: four tiles in chain order, each with identity mark, name, role, model tag and state word; connectors between consecutive tiles.
- Log: a fixed-height list of recent lines with elapsed time, step logo or mark, optional note and cost.
- Footer: holder name and what they are doing, one line.
- Controls: Restart and Pause / Resume while live; Replay at the end.

Demo data (ours):
- Title: "Task Relay Playback". Task line: "Write a weekly incident summary from the on-call notes".
- Four agents in order: "Intake" (role "Triage", model tag "Model A"), "Investigator" (role "Research", model tag "Model B"), "Drafter" (role "Writing", model tag "Model C"), "Checker" (role "Review", model tag "Model D"). Each agent has its own accent.
- Events, in order: run started from a ticketing source; parsing the request; intake classifies the request and hands to the investigator; investigator gathers the notes and hands to the drafter; drafter writes the summary and hands to the checker; checker reviews the draft with one note and ends the run as approved. Each step carries a small cost. Two steps carry a tool logo; one carries a logo with its own square fill.
- Footer text for each agent's `doing` value is our own wording.

Visible at rest, with `autoPlay` off and the run at the start:
- Header with title, task line and a zero total cost.
- Four agent tiles, the first holding the task with its holder treatment; the other three waiting.
- Log with the run-start line and one parsing line.
- Footer reading that the first agent has the task.
- Controls: Restart and Pause, with Pause available.

Acceptance checks (continued):
15. The gallery lane shows four equal-width agent tiles in one row at desktop width, connectors between each consecutive pair.
16. At rest the first tile is the only holder and the other three show waiting; no tile is marked done.
17. The header total cost reads zero at the start and increases only as the playback clock passes each costed event.
18. Log lines that have not yet reached their time are not visible at rest; the log shows exactly the lines whose time has passed.
19. The gallery's final event is the checker's approval, and at the end the control row shows Replay in place of Pause.
20. The agent card for Investigator lists only the steps that Investigator performed and offers Jump to the moment it received the task.
