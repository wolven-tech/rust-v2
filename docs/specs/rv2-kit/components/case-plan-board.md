# Case Plan Board

Source item: affectUI Pro `components/case-model` (functional reference only; see README).

## Purpose
Shows one open case being worked through a plan of stages. Each task starts only once what it depends on is in place, so a person reading the board can see at a glance what is running, what is waiting and on what, and which judgement calls a human still has to make. Suited to claims, support tickets, compliance checks and onboarding, where work begins as soon as its inputs arrive rather than on a fixed sequence.

Several cases can sit behind folder-style tabs; one is open at a time.

## Data
| Field | Type | Meaning |
|---|---|---|
| `cases` | CaseFile[] | Several cases shown as tabs. When omitted, the single-case props below apply. |
| `default_case_id` | string, optional | Case open first. Defaults to the first. |
| `on_case_change` | (case_id: string) => void | Fires when another case's tab is opened. |
| `name` | string | One case: label on its tab. |
| `detail` | string, optional | One case: a line shown on hover over its tab. |
| `accent` | colour token, optional | One case: tints its tab and folder icon. Defaults to the palette in order. |
| `stages` | Stage[] | `{ id, label }`. Shown left to right, in order. |
| `items` | Item[] | `{ id, label, arrives_at_ms? }`. The case file along the top: documents and data. An item with an arrival time shows as pending until the host's clock passes it. |
| `tasks` | Task[] | `{ id, stage_id, label, kind, performer, agent_id?, accent?, avatar?, logo?, entry?, optional?, duration_ms? }`. |
| `milestones` | Milestone[] | `{ id, stage_id, label, entry? }`. Pills beneath the tasks of their stage. |
| `planned` | string[] | Ids of optional tasks already planned at start. |
| `auto_approve` | boolean | When true, a person's task approves itself after a short pause, as if decided. Defaults to true. When false, only the card's Approve action approves. |
| `loop` | boolean | When the case closes, it starts again from the beginning. Defaults to true. |
| `on_approve` | (task_id: string) => void | Called when Approve is pressed on a person's task card. |
| `on_plan` | (task_id: string) => void | Called when Plan task is pressed on an optional task's card. |
| `class_name` | string, optional | Extra class on the root, for setting colour tokens. |

`kind` is one of `agent`, `person`, `tool`.
- `agent`: its card carries a mark chosen by `agent_id` and tinted by `accent`.
- `person`: its card carries the person's avatar and waits for approval.
- `tool`: its card carries the tool's logo.

`entry` lists every item, task and milestone the task waits for. All of them must be in place before the task starts. A task whose entry is empty starts when the case opens.

`optional: true` makes the task discretionary. It stays dormant until someone plans it, then runs like any other task.

`duration_ms` is how long the task runs once started. Its progress counts through the run and the task finishes when the run ends.

## Anatomy
In reading order, top to bottom:
1. Tab row, when several cases are given: one tab per case, with the open case's tab in front. Tabs carry the case's name; a folder icon in the case's accent leads each name.
2. Toolbar at the trailing side of the case area: the case's item count as a row of labelled document chips, then Pause and Restart controls.
3. Case file: a strip of documents across the top of the case area. Each item shows its label and whether it is in yet.
4. Stage area: one column per stage, drawn as a dashed panel with the stage label at its top edge. Stages sit side by side in order.
5. Task cards: stacked cards inside their stage. Each card carries, top to bottom: kind mark or avatar or logo with the task label; who performs it; state badge; a progress or count figure on the trailing side.
6. Connectors: dotted lines from each entry to the task it gates, drawn between the cards and the diamond markers that sit on the card edges. A diamond is hollow while its task has not started, filled once done.
7. Milestone pills: below the tasks of their stage. A milestone shows a check once everything in its entry is done.
8. Detail card: opens beneath a task or milestone on activation. Shows the stage, when it started or how long it took, the list of what it waits for with each entry ticked once satisfied, and the action the card offers (Approve or Plan task) where one applies.

## States
Task states, in the order they progress:
- **Waiting:** its entry is not yet satisfied. The diamond is hollow. The card lists what it still waits for, and that list is the primary explanation shown on the card.
- **Ready:** entry satisfied but not yet running, a brief handover moment. Shown as waiting for a moment, then starting.
- **Starting:** a soft fill sweeps through the card, entering from the connector that feeds it.
- **Working:** the agent mark animates or the person's card shows the awaiting-approval state while progress advances. The name shimmers gently. Counts show completed out of total for tasks with sub-steps.
- **Awaiting approval (person tasks):** the card offers Approve. The card stays in this state until approved, either by the person or by the automatic approval when enabled.
- **Done:** the card shows a done badge. The connectors leaving it turn to the active colour and a light travels along them. The diamond at the far end fills.
- **Dormant optional:** a dashed card reading "Not planned" with a Plan task action.
- **Planned optional:** the dashed card becomes a regular card in the waiting state, and its entry drives the rest of the plan.

Milestone states:
- **Open:** not all entry items are done. Shown without a check.
- **Reached:** a check pops into the pill once everything in its entry is done.

Case states:
- **Running:** tasks progress as their entries are satisfied.
- **Holding:** the run is paused by the Pause control. Running stops at the current step and resumes on Pause again.
- **Closed:** every non-optional task and every milestone is done, or the case is otherwise complete. When `loop` is true the case restarts after a brief pause; otherwise it stays closed.
- **Restarting:** a manual Restart clears progress and starts the case from its first step, keeping any optional tasks that were planned.

Item states: pending (shown dashed, with a clock mark, until its arrival time) and in (solid, with a label the host can read).

Empty stage: a stage with no tasks still shows its panel and label so the plan's shape stays visible.

Switching cases: the chosen tab moves forward into the case area, the open tab steps back and dims, the old case fades out while the new one fades in and starts its run from the beginning.

Open card: while a detail card is open, the run holds. Closing the card resumes it.

## Interactions
- **Pointer, task card:** opens its detail card beneath it. Activating the same card again closes it.
- **Pointer, Approve in a person's card:** calls `on_approve` with the task id, then the task moves to done.
- **Pointer, Plan task in an optional card:** calls `on_plan`; the task becomes planned and enters the waiting state.
- **Pointer, milestone pill:** opens its detail card.
- **Pointer, case tab:** opens that case.
- **Pointer, Pause and Restart:** toggle and reset the run as described under States.
- **Pointer, document chip:** shows the document's label in full.
- **Keyboard, Tab:** moves through the open case's tab, Pause, Restart, then each task and milestone in turn, in reading order.
- **Keyboard, Left or Right arrow, Home, End (on tabs):** open the previous, next, first or last case.
- **Keyboard, Enter or Space (on a task or milestone):** opens its detail card and moves focus into it.
- **Keyboard, Approve or Plan task inside the detail card:** activates the action.
- **Keyboard, Esc:** closes the detail card and returns focus to the task it belongs to.
- **Pointer press outside an open detail card:** closes it.
- Hover over a waiting task reveals its waits list without opening the card.

## Motion (functional)
- When a task finishes, its outgoing connectors turn to the active colour and a light with a short trailing tail travels along them to the next diamond.
- The diamond at the far end fills as the light arrives, and the next task starts.
- A starting task gets a soft fill that passes through it from the side where its connector arrives.
- A working agent's mark gently animates; the task name shimmers while it runs.
- A document drifts into the case file as it arrives; a reached milestone's check pops into place.
- Switching cases: the chosen tab grows forward into the case area while the open tab recedes; the old case fades out as the new one fades in.
- Reduced motion requested: no light travels, no fill sweeps, no document drifts, no shimmer, no folder grows, and no case fades. Every state change still happens and is still readable.

## Accessibility
- Each task is a button. Its accessible name includes the task label, who performs it, its state word, and whether it is optional.
- Each milestone's accessible name includes its label and whether it is reached.
- Cases form a tablist. Each tab's name includes the case name and whether it is open; only the open tab is in the tab order.
- The case file is a list. Each item's name includes its label and whether it has arrived.
- A polite live region announces what just happened: a task started or finished, a document arrived, a milestone was reached. It does not announce every intermediate progress tick.
- Focus rings show only for keyboard focus.
- Names in any script keep their own text direction. The plan and its cards read left to right; under a right-to-left document direction the stages also run right to left, and the case tabs follow the same order.
- The run holds while a detail card is open, so a screen reader user is not talking over a moving board.
- Colour is never the only carrier of state: each state has a word or a mark as well.

## Responsive
- The case sits in its container at its natural layout, scaled down to fit the width so it never grows beyond its natural size.
- Below a practical minimum scale, the whole plan scrolls sideways inside its own container, with a soft edge fade on the side that has more content. The page itself never scrolls sideways.
- Detail cards close when the plan is scrolled, so they do not float over the wrong task.
- With many cases, tab names shorten; the full name shows on hover and in the accessible name.
- With a full case file, document chips collapse to icons; the full label shows on hover.
- Phone width: the plan remains usable by scrolling within its own container. The case file and tabs keep their order.

## Theming
- Dark and light themes follow the host. The host's dark setting, usually the document root carrying a dark class or a dark theme attribute, switches the component.
- Colours for the solid folder, the case accents and the page background come from design tokens the host can set on the component's root, so the folder matches the page behind it in either theme.

## Composition hints
Tabs with tablist roles, card, badge, dashed panel for stages, connector layer, diamond markers, pill for milestones, popover or inline detail card, live region, icon set for kinds, progress count, toolbar with toggle and reset buttons, document chip.

## Acceptance checks
1. With a case of three stages and a task whose entry lists two items, the task is in the waiting state and its card lists both items as unmet until both arrive.
2. Once both items arrive, the task enters the starting state and then the working state; no action is needed.
3. A task of kind person waits in an awaiting-approval state; with `auto_approve` false only its Approve action moves it on, and `on_approve` is called with its id.
4. With `auto_approve` true, a person's task approves itself after a short pause and `on_approve` is not required to advance it.
5. An optional task with no id in `planned` shows the Not planned state and a Plan task action; activating it calls `on_plan` and the task moves into the waiting state.
6. A milestone with an entry shows no check until every entry is done, then shows the reached check.
7. Activating a task card opens its detail card beneath it with stage, timing information and the list of waits; Esc closes it and returns focus to the card.
8. While a detail card is open, the run is held: no task changes state until it closes.
9. With several cases supplied, activating a non-open tab calls `on_case_change` and shows that case's run starting from the beginning. Left and Right arrows move between tabs.
10. The Pause control holds the run and the Restart control clears progress and starts the case again.
11. With `loop` true, a closed case starts again automatically; with `loop` false it stays closed.
12. With reduced motion requested, all state changes still occur and no motion plays.
13. Tab order runs: open tab, Pause, Restart, then each task and milestone in reading order.
14. At phone width the page does not scroll sideways; the plan scrolls inside its own container.
15. In dark mode, all text, connectors and state badges remain readable on the surrounding background.

## Amendment: structure and demo

Layout archetype: a folder-tab case board. A row of case tabs sits above a single case area. The case area carries a file strip at its top, then a row of stage columns. A toolbar sits at the top trailing edge of the case area. Information cards open beneath whichever task is active.

Demo data (ours). Three claims shown as tabs; the first open at rest:
- Stages: "Intake", "Assessment", "Settlement".
- Case file items at rest: "Claim form", "Policy", "Photos", all arrived.
- Intake: "Read the claim" (agent, Done), "Check the cover" (agent, Done), "Claim covered" (milestone, reached after both prior tasks).
- Assessment: "Assess the damage" (agent, Working), "Price the repair" (agent, Waiting on the damage assessment), "Site visit" (person, optional, Not planned).
- Settlement: "Approve the payout" (person, Waiting for approval), "Pay out" (tool, Waiting on the approval), "Claim settled" (milestone, open).
- Second case: a different plan with the same stage names but different tasks, to show the tab switch.

Visible at rest in the gallery: the first case open with its tab in front and the two others behind; Intake complete; the damage assessment working; one optional task dormant; one person task waiting; one milestone reached and one open; the toolbar with Pause and Restart.

Acceptance checks (continued):
16. The gallery shows three case tabs with the first open and the other two stepped back.
17. The first case's Intake stage shows two done tasks and a reached milestone with a check.
18. The Site visit task in Assessment shows the dormant optional state with a Plan task action and no state word of running.
19. The Approve the payout task shows the awaiting-approval state and the Approve action.
20. Activating the second tab switches the case area to the second case and its tasks show their own states.
