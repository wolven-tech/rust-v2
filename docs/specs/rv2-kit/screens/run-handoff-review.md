# Run Handoff Review

Source item: affectUI Pro `screens/agent-handoffs` (functional reference only; see README).

## Purpose
The detail page for one run in which several people, agents and tools pass work along. It shows who did what, where work changed hands, and which hand-offs are waiting for a person's approval. A reviewer can read the whole run as lanes plus a dated list of hand-offs, and decide a pending approval from either place. Use it for runs that stop for approval. Do not use it as a time axis with durations (that is the run timeline screen) or for one agent's tool calls.

## Data
| Field | Type | Meaning |
|---|---|---|
| `title` | string | Run name, shown in the page head. |
| `run_number` | string | Identifier shown in the breadcrumb and in the overflow menu. |
| `lanes` | Lane[] | One lane per participant. A participant is a person, an agent, or an external tool. Lane order is the display order. |
| `tasks` | Task[] | Tasks in execution order. Each carries the lane it runs in, its position in the run, and the output it hands to its successor. |
| `handoffs` | Handoff[] | Derived from tasks: each task that passes work to another lane becomes one row. Rows are ordered newest first. |
| `step` | integer, optional | Pins the run to one step. When omitted, the component plays the sample run itself. |
| `steps` | { done, active, waiting? }[] | The run step by step, as lists of task identifiers. A step with `waiting` holds the run at an approval. |
| `on_approve` / `on_reject` | (task) => void | An approval was decided from a flagged row or from a task card. |
| `on_stop` | () => void | The person pressed Stop run. |
| `loading` | boolean | Shows the page in its loading shape. |
| `empty` | boolean | The run has not started. Shows a note in place of the diagram. |
| `workspace` | string | Workspace name in the sidebar. |
| `on_navigate` | (label) => void | Called with the label of a sidebar item. |

Lane:
- `name`, `role` (short description), `kind` (person, agent or tool), `mark` (an icon or glyph that identifies the kind).

Task:
- `name`, `lane`, `state` (pending, running, done, failed, waiting_approval), `output` (what the next lane receives, named in plain words), `started_at`, and optional `needs_approval`.

Handoff row (derived):
- `from` (lane), `to` (lane), `what_changed_hands` (the output text), `state` (in progress, handed over, failed, waiting for you, approved, rejected), `at` (time of the handoff), plus expandable detail: who gave the work, who took it, what each did, its state and time.

## Anatomy
In reading order, top to bottom:
1. Page head: the run title at the leading edge; a Stop run control and an overflow menu at the trailing edge.
2. Swimlane diagram: one horizontal lane per participant, labelled with name and role at the leading edge. Tasks sit in their lane in execution order. Connectors run from a task to the task it hands to, and a non-solid connector, visually distinct from solid ones, marks a hand-off still in the future. Approval points are drawn as a decision marker on the lane of the approving person; a card for that marker explains what is being approved.
3. Divider: a draggable line between the diagram and the list. It sets how much height goes to each.
4. Hand-off list: column headers From, To, What changed hands, State, At. Each row is a single hand-off.
5. Flagged row: a row awaiting approval carries Approve and Reject controls inline at the trailing side of the row.
6. Expanded row: opening a row shows both sides of the hand-off (who gave the work and who took it), what each did, the state and the time.

## States
- **Run not started (`empty`):** the diagram is replaced by a note saying the run has not started. The list shows no rows.
- **Running:** the Stop run control is available. A running task is marked by a live mark that animates in its lane.
- **Waiting for approval:** the run holds. The approval task is highlighted in its lane, its decision marker is emphasised, and the row carries a "Needs you" tag plus Approve and Reject. The row state reads waiting for you.
- **Approved:** the row reads handed over, the decision marker resolves, and the run continues to the next step.
- **Rejected:** the row reads rejected. The downstream tasks that depended on the approval do not run.
- **Failed task:** the task shows a failure mark in its lane and its outgoing hand-off row reads failed. The run does not continue past a failed task unless the host supplies a new step.
- **Completed:** the run's status reads shipped. Remaining decision markers resolve to done.
- **Stopped:** after Stop run, the status reads stopped and no further steps play.
- **Loading:** the head, lanes and rows show neutral placeholders. The page keeps its layout size.
- **Pinned step:** when `step` is supplied, the diagram and list show exactly that step; no playback happens.
- **Playing (sample):** without `step`, the run advances one step at a time and holds at any step marked `waiting` until a decision is made.

## Interactions
- **Pointer, lane task:** opens that task's card, which shows the task's name, lane, state, time and output. Decisions on an approval can be made from its card.
- **Pointer, row:** opens or closes the row. Only one row needs to be open at a time for the spec; opening another does not require closing the first.
- **Pointer, Approve / Reject on a flagged row:** calls `on_approve` or `on_reject` with that task. The row updates to its decided state.
- **Pointer, divider:** drag to change the height split between diagram and list. Double-click resets the split to its default.
- **Pointer, Stop run:** calls `on_stop`.
- **Keyboard, Tab:** moves through the diagram's lanes and tasks, then the rows, then a flagged row's Approve and Reject.
- **Keyboard, Up / Down arrows:** moves from row to row in the list.
- **Keyboard, Up / Down on the divider:** changes the split by a small step; with Shift, by a larger step. Home gives the largest list area, End the smallest.
- **Keyboard, Enter on a row:** opens or closes it.
- **Keyboard, Enter on a task in the diagram:** opens its card.
- **Keyboard, Esc:** closes a task's card and returns focus to the task.

## Motion (functional)
- The sample run plays step by step. It holds at an approval until a decision is made.
- A newly added hand-off appears at the top of the list; rows below slide down to make room.
- Opening a row unfolds its detail to its natural height.
- A running task's live mark animates continuously.
- With reduced motion requested, all of the above apply instantly and the live mark is static.

## Accessibility
- The run's state is announced as a status when it changes to waiting, shipped or stopped.
- Each list row is named with its from lane, to lane, what changed hands, its state and time, and says whether it is open or closed.
- Each task in the diagram is a button named with its lane and its state word.
- A flagged row's Approve and Reject controls are reachable by keyboard and named with the task they decide.
- Focus rings show for keyboard focus only; inside the list they sit inside the row edge so they are not clipped.
- Phase and state are always expressed in words, never by colour or glyph alone.

## Responsive
- Wide: the diagram shows whole; the list fills the remaining height. The divider lets the user trade height between the two.
- When the diagram is taller than its region, the lanes scroll inside the diagram; the list does not scroll sideways.
- Narrow: the list drops its State column; on phones it also drops What changed hands. An expanded row stacks its two sides vertically.
- Phone width: a flagged row's Approve and Reject controls take the full row width. The diagram scales down to fit its card.
- The page never scrolls horizontally at phone width.
- Theme-aware: follows the host's light or dark setting.

## Composition hints
Page head with title and actions; lane diagram with lane labels, task cards, connectors and a decision marker; resizable split pane; data list with expandable rows; state badge; primary and secondary buttons for approve and reject; overflow menu; status announcer; live animated mark.

## Acceptance checks
1. The sample run, with no `step` supplied, advances and holds at the approval step with a "Needs you" tag on the approval row.
2. Activating Approve on the flagged row calls `on_approve` with that task and the row changes to its approved state.
3. Activating Reject calls `on_reject` with that task and the row changes to rejected.
4. Pinning `step` to a value before the approval shows exactly that step with no playback.
5. Stop run calls `on_stop` and the run status reads stopped.
6. With `empty` true, the diagram is replaced by a not-started note and the list has no rows.
7. With `loading` true, placeholders replace the head, lanes and rows, and the page keeps its size.
8. Tab reaches lane tasks before rows, and reaches a flagged row's Approve and Reject after that row.
9. Arrow keys on the divider change the split, Home and End reach its limits, and double-click resets it.
10. Enter on a row toggles its detail; Esc closes an open task card and returns focus to the task.
11. Each row's accessible name contains from, to, what changed hands, state and time.
12. At phone width the State column is absent, the flagged row's controls are full width, and there is no horizontal page scroll.
13. A failed task's outgoing hand-off row reads failed and its state word appears in the accessible name.
14. With reduced motion requested, no row slides, no detail unfolds gradually and the live mark does not animate.

## Amendment: structure and demo

**Archetype: swimlane diagram above a dated hand-off list.** A page head sits on top. Below it, a diagram with one lane per participant, and beneath it a list of hand-offs, newest first, separated by a draggable divider.

**Parts that must exist**
- Page head: run title, Stop run control, overflow menu.
- Lanes: seven participants in this order: the human owner, a planner, a researcher, a coder, a tester, a writer, and a deployment tool.
- Tasks: placed in their lane left to right in execution order, with connectors to the next task. Hand-offs not yet made are marked by a non-solid connector, visually distinct from solid ones.
- Approval marker: one decision marker on the owner's lane near the end of the run, with its label beside it.
- Hand-off list: five columns at desktop width. Rows are newest first.
- Flagged row: the row for the pending approval carries Needs you, Approve and Reject.

**Demo data (ours, not affectUI's)**
- Run title: "Ship the release fix". Run number: "R-1042".
- Lanes: "You" (owner), "Planner" (splits the work), "Analyst" (finds causes), "Developer" (writes code), "QA" (runs checks), "Writer" (docs and notes), "Deploy" (ships).
- Tasks, in order: split into subtasks; investigate the cause; patch the defect; run the check suite (this task fails at first); update the old checks; rerun the checks; draft release notes; approve release (the approval); publish notes; ship to production.
- Hand-offs, newest first, at rest after the sample run reaches its approval:
  - QA to You, "Approve release", needs you (flagged).
  - Writer to You, "Notes draft", waiting for you.
  - Developer to QA, "Patch v2", handed over.
  - QA to Developer, "Two failing checks", handed over.
  - Developer to QA, "Patch", failed.
  - Analyst to Developer, "Root cause", handed over.
  - Planner to Writer, "Two tasks", handed over.
  - Planner to Analyst, "Two tasks", handed over.
  - You to Planner, "The request", handed over.

**Visible at rest after playback reaches the approval:**
- Diagram with the failed task marked in its lane, the approval marker lit and the connectors to the approval drawn as completed up to it.
- Flagged row at the top of the list with Approve and Reject.
- Waiting row for the notes draft.
- The Stop run control and overflow menu in the head.
- Remaining steps drawn muted and non-solid.

**Acceptance checks (continued)**
15. At desktop width the diagram shows seven lanes; the approval marker sits on the owner's lane.
16. The top list row is the flagged approval and shows Needs you with Approve and Reject; the second row reads waiting for you.
17. The failed hand-off row reads failed; its task in the diagram is marked failed in its lane.
18. The divider sits between diagram and list; dragging it up gives the list more height.
