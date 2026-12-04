# Chat-Built Workflow Studio

Source item: affectUI Pro `screens/ai-chat-workflow` (functional reference only; see README).

## Purpose
A three-pane screen where a person describes an automation in a chat and watches the assistant assemble it as a graph of steps on a canvas beside the chat. Each step is tested against sample rows, failures are repaired and reported in the chat, and any test that would touch real data asks first. The person sees what every step received and produced, not only a final summary. Used for workflow builders where an assistant constructs the workflow and the person reviews it.

Not for: a builder where people place and wire nodes by hand, or a team of agents working on one prompt.

## Data
| Field | Type | Meaning |
|---|---|---|
| `prompt` | string | The prompt the screen opens with. The sample build plays it. Empty starts with no workflow. |
| `chats` | Chat[] | Entries in the sidebar. Each has a title, a scope label and a state. |
| `workspace` | string | Name shown at the top of the sidebar. |
| `workflow` | Workflow | Title, breadcrumb path (scope and name), steps, groups, edges, and a status: draft, needs-you, or published. |
| `steps` | Step[] | Nodes on the canvas. Each step: `step_key`, `title`, `kind` (a group label such as Generate, Schedule, Review), `provider` (display name), `icon`, `state` (pending, running, done, failed, skipped, needs-you), `items_in` and `items_out` counts, `duration_ms`, `summary` line, and `input_rows` / `output_rows`. |
| `groups` | Group[] | Named sets of steps. Each group has a colour tag used on the canvas and in the logs. |
| `edges` | Edge[] | Connections from one step to the next. An edge has a label (for example "2 passed", "failed", "without brief") and a branch name. |
| `runs` | Run[] | Test runs. Each: `mode` (`sample` or `live`), `started_at_ms`, `state`, and per-step results. |
| `logs` | LogRow[] | One row per step per run, in execution order. Shows step title, group tag and duration. |
| `messages` | ChatMessage[] | Assistant and person messages. A message can be plain text, a list, or carry a question card. |
| `question` | Question, optional | A pending question in the chat: text plus answer buttons. Its buttons are replaced by the chosen answer once resolved. |
| `loading` | boolean | Shows placeholder lines in the chat and placeholder steps on the canvas and in the logs. |
| `empty` | boolean | No workflow yet. The canvas waits and the assistant offers a first prompt. |
| `on_prompt` | (prompt: string) => void | A message is sent from the composer. The host builds steps and feeds them back. |
| `on_run` | (mode: "sample" \| "live") => void | A test run starts, from the assistant or from the canvas control. Sample runs use made-up rows; live runs touch real data. |
| `on_resolve` | (block: string, action: string) => void | A question was answered. The answer replaces its buttons. |
| `on_publish` | () => void | Publish was pressed. |
| `on_navigate` | (label: string) => void | A sidebar item was activated. |
| `format_duration` | (ms: number) => string | Renders step durations. Default: seconds with one decimal place under a minute, milliseconds below one second. |

Props are controlled by the host except for pane sizes, sidebar fold state, sheet open state, selected log row and canvas view, which the component owns.

## Anatomy
Left to right, with the sidebar optional at the far left:

1. **Sidebar** (folded by default): a workspace name, a search affordance, and a list of chats; a utility row at the foot with the person's initials. It can be folded to an icon rail.
2. **Chat pane** (fixed-width by default, resizable): a header with the assistant name, a history control and a new-chat control; a scrolling thread; a composer at the foot with an attach control, a plan/auto mode selector, a voice control and a send control.
3. **Canvas pane** (takes the remaining width):
   - Top-left: breadcrumb of scope and workflow name.
   - Top-right: a status tag ("needs you" when a question is open) and a Publish button.
   - Main area: step cards joined by curved edges. Groups are laid out left to right in flow order; a branch drops down into its own row.
   - Edge labels show the count or condition on each connector.
   - A branch that no run took is drawn dashed and marked as skipped.
   - Bottom-centre: a Test workflow control.
   - Bottom-left: view controls: zoom out, zoom in, fit to view, and a follow toggle.
4. **Logs pane** (docked along the bottom of the canvas, resizable, can fold to its header):
   - Header: "Logs" with a sample/live data tag.
   - Left column: a list of run results grouped by group tag, one toggle button per step, showing step title and duration. A success summary line sits at the top when the run succeeded.
   - Right area: a table header with the selected step's title, a source tag naming the data it reads, and two tabs, Input and Output, with an item count. Below: a table of rows for the selected tab, one column per field.
5. **Sheet** (overlay dialog): opened from a sheet card in the chat or from a sheet name in the logs. It shows the rows of a sheet at a point in the run.

Step card, read top to bottom: group tag above the card (only on the first step of a group); a provider line with icon and name; the title; a one-line summary; a footer with item count and duration; a state mark at the trailing edge of the title row.

## States
**Workflow:**
- `empty`: canvas shows an invitation; the chat offers a first prompt. No logs.
- `loading`: placeholder lines in the chat, placeholder step cards on the canvas, placeholder rows in the logs. The composer stays usable.
- `building`: the assistant is adding steps. Steps drop in one by one within their group; edges draw in after the steps they join. The assistant's words arrive a few at a time.
- `ready`: steps settled, no run yet. Logs show a line saying a run will use sample rows.
- `running`: a light runs along the edge into the step currently working; that step shows a running mark and a shimmer on its summary line. Steps already finished show their done mark and item count.
- `passed` / `failed` for a run: the run summary line reads success or failure; failed steps show a failed mark.
- `needs you`: a question is open. The status tag shows its warning form and the chat shows a question card with answer buttons.

**Step:**
- `pending`: muted body, no duration.
- `running`: running mark; summary shimmers; item count not yet shown.
- `done`: done mark; item count and duration shown.
- `failed`: failed mark; the summary states the failure in words.
- `skipped`: rendered dashed and muted with the words "Skipped" and a reason, for example "no items on this branch".
- `needs you`: a step awaiting the person's answer carries a waiting mark and a label.
- `changed by assistant`: a step the assistant just edited is highlighted once, then returns to normal; the highlight does not repeat.

**Run mode:**
- `sample`: logs carry a "Sample data" tag. The chat reports that nothing was read from or written to the real source.
- `live`: logs carry a tag naming the real source. Before a live run starts, the chat asks a confirmation question that states what will be overwritten and gives "Run live test" and "Not yet" answers.

**Chat question:**
- `open`: question text and buttons.
- `answered`: buttons are replaced by a short line naming the answer.

**Logs row:**
- `selected`: the row is pressed; its table shows the selected step.
- `unselected`: default.

**Input/Output tab:**
- `active`: the tab is pressed; the table below shows that side.
- Input table shows the rows the step received; Output shows the rows it produced. For a step with no items in a run, the table shows a short sentence saying the step has not run yet.

**Pane edges:** a resize edge is idle, hovered (shows a grip), or focused (shows a ring for keyboard use only).

## Interactions
- **Composer, send:** sends the prompt through `on_prompt`. Enter sends; Shift+Enter adds a line. The composer clears on send.
- **Composer, slash commands:** typing a slash opens a command list; the list is dismissed by Esc.
- **Question button:** calls `on_resolve` with the block identifier and action; the buttons are replaced.
- **Test workflow (canvas):** starts a sample run through `on_run("sample")`.
- **Run live test (chat question):** only reachable through a question card; calls `on_run("live")`.
- **Step, pointer click:** selects the step and shows its data in the logs (selects the matching log row and opens its Input tab).
- **Step, double-click:** nothing further in the demo; reserved for the host.
- **Log row, click:** selects that step and shows its data. Toggle buttons: pressed state follows selection.
- **Input / Output tabs:** click switches the table.
- **Sheet card in chat, or sheet name in logs:** opens the sheet dialog over the canvas.
- **Sheet dialog:** closes with its Close control, Esc, or a click outside it. Focus returns to what opened it.
- **Zoom controls:** zoom out and in step the canvas view; fit-to-view shows the whole workflow. Zooming by hand disables auto-follow; dragging the canvas also disables it.
- **Follow toggle:** shows as pressed while on. On: the view glides to each card that appears or starts running. Off: the view only pans on demand.
- **Canvas drag:** pans the canvas and turns follow off.
- **Pane edges:** drag resizes the adjacent pane within limits (below). Double-click on an edge restores the default size. Arrow keys on a focused edge resize by a step; Home and End set the smallest and largest size.
- **Sidebar fold:** toggles the sidebar between expanded and icon rail. Starts folded.
- **Logs fold:** folds the logs pane to its header; activating the header unfolds it.
- **Publish:** calls `on_publish`.

Keyboard on the canvas:
- Tab: moves focus into the steps as a single stop. Focus lands on the last-focused step or the first step.
- Arrow keys (up, down, left, right): move focus to the nearest step in that direction as drawn. Moving down a branch and along the flow both count. A step outside the visible area is scrolled into view with a glide.
- Home: first step. End: last step.
- Enter on a step: shows that step's data in the logs.
- Esc: closes any open sheet; if none, returns focus to the canvas container.

## Motion (functional)
- Steps drop in one at a time inside their group; edges draw after their target step appears.
- In a run, a light moves along the edge into the working step; the working step's summary shimmers while it works.
- When a step's item count is settled, the count appears over the edge that fed it.
- The assistant's words reveal in small chunks, not character by character.
- A changed step glows once.
- Canvas glides to new or running cards when following is on.
- Reduced motion: no drop-ins, no light along edges, no shimmer, no glow, no word-by-word reveal. All changes apply at once and the final state is shown.

## Accessibility
- Each step is named with its title, its state word and its duration in one accessible name, for example "Write post, done, two items, one point one seconds" (words only, never glyph alone).
- Steps are reachable as one Tab stop; arrow keys move between them.
- The logs list is a set of toggle buttons; the pressed state reports selection.
- Input and Output are a tablist with proper selected state.
- The step's data is a named region that can be scrolled with the keyboard.
- The sheet opens as a dialog; focus goes to Close on open and returns to the opener on close.
- The chat thread is a live region; new assistant messages and questions are announced politely. Streaming text is not announced word by word; the message is announced once complete.
- Focus rings show only for keyboard navigation, never on the composer when typing.
- Text in names, titles and table cells takes its direction from its content (auto direction), so right-to-left text reads correctly. Clipped text shows in full on hover and on focus.
- Status tags state their words ("needs you", "published") and do not rely on colour alone.
- Skipped branches say "skipped" in words.

## Responsive
- Sidebar starts folded. Chat keeps a default width that narrows on small viewports. Canvas and logs take the rest.
- Pane edges resize within limits: the chat has a minimum and maximum width and the canvas keeps a minimum share; the logs can shrink to their header and stop when the canvas reaches a minimum height; the steps list has its own minimum and maximum. Double-click on any edge restores the default.
- The canvas never draws cards larger than the chat's text; about three cards are in view at once, or the whole workflow when it fits. It refits when a pane resizes.
- In a narrow work area, steps stack top to bottom and the logs list runs along the top of the table.
- On phone width, the chat and the workflow switch at the top of the screen via a two-option control. The chat option shows a marker when a question waits. No horizontal page scroll; the canvas and tables scroll inside their own containers.
- Dark mode follows an ancestor's dark setting (class or data attribute on the root element).

## Composition hints
Pane layout with resizable edges, chat thread with composer, question card, canvas with draggable and zoomable view, step card, group tag, edge with label, dashed skipped edge, logs list of toggle buttons, tab set, data table, dialog sheet, status tag, icon rail sidebar, live region, skeleton placeholders, slash-command list.

## Acceptance checks
1. With `loading` true, chat lines, canvas steps and log rows show placeholders; the composer stays usable.
2. Sending a prompt calls `on_prompt` with the exact text and clears the composer.
3. Pressing Test workflow calls `on_run("sample")`; the logs carry a "Sample data" tag and the run's summary line appears on completion.
4. A live test offered in the chat shows a question with "Run live test" and "Not yet"; choosing either calls `on_resolve` and replaces the buttons with a short line naming the answer.
5. A step in `failed` shows the failed mark and a summary naming the failure in words; the logs show the same failed mark.
6. A branch no run took is drawn dashed and its card reads "skipped" with a reason.
7. Tab enters the steps as one stop; arrow keys move focus to the nearest step in the direction pressed, including down into a branch.
8. Enter on a focused step selects the matching log row and shows its Input tab.
9. In the logs, Input and Output are a tablist; switching tabs changes the table and the selected state.
10. Opening a sheet from a chat card places focus on Close; Esc closes it and returns focus to the card.
11. Zooming by hand turns follow off; the follow toggle reads as pressed only when following.
12. Dragging a pane edge resizes within its limits; double-click restores the default.
13. With reduced motion requested, steps appear without drop-in, edges draw at once, and no shimmer or glow runs.
14. At phone width the page does not scroll sideways; the chat and workflow are switched by the top control, and the question marker shows on the chat option while a question waits.

## Amendment: structure and demo

Layout archetype: a three-pane workbench. Left, a chat pane of fixed width with a thread and composer. Right, a canvas with the workflow graph and, docked along its bottom, a logs pane. The sidebar is folded in the gallery.

**Demo workflow (ours):** "Weekly newsletter drafts", under the scope "Team / Editorial". Source sheet named "Story pitches". The user prompt reads: "Every Friday, turn the pitches in my Story pitches sheet into newsletter blurbs and queue them for the send list."

**Demo steps (ours), in flow order:**
- Group "Read" (tag): step "Pull pitches", provider "Sheets", reads the sheet; done; 6 items out.
- Group "Draft" (tag): step "Write blurb", provider "AI model", one blurb per pitch; done; 4 items out. Its edge to the next step is labelled "4 with a headline".
- Branch from "Write blurb": step "Ask for a headline", provider "Email", for pitches with no headline; done; 2 items out. Its edge is labelled "2 without".
- Group "Check" (tag): step "Length check", provider "Code", checks word count and forbidden phrases; done; edges split into "passed" (3 items) and "failed" (1 item).
- Group "Queue" (tag): step "Write to send list", provider "Sheets", sets status and send date on passed items; done.
- Branch from "Length check" on the failed edge: step "Flag for editor", provider "Chat", its items are none in this run; drawn dashed with the word "Skipped" and the reason "no items on this branch".

**Chat (ours):** the user message, then the assistant's reply in three parts: a plain sentence stating what was built ("Built: 6 steps. I will test with sample rows first."); a result paragraph stating a test passed and naming one problem found and repaired (the blurb step first read a column that does not exist in the sheet and wrote placeholders; it now reads the pitch column); a closing line stating the test passed. A question card follows: "Run a live test on Story pitches?" with the note "Overwrites status and send date on 3 rows" and buttons "Run live test" and "Not yet".

**Logs (ours):** sample tag on; the list shows the group tags and steps in run order with their durations; the selected row is "Write to send list". Its table, under the Output tab, shows 3 rows with columns: pitch, headline, status, send_date; status reads "Queued" on each row. Input tab shows the 3 rows with columns: pitch, word_count, result.

**Visible at rest:** the chat with the prompt, the reply and the question card; the canvas with five steps in three groups, one dashed skipped branch, two edge labels; the Test workflow control; the logs with the selected row and the Output tab active; the Publish control and a "needs you" status tag.

**Acceptance checks (continued):**
15. The gallery shows the chat, canvas and logs panes side by side at desktop width; the sidebar is folded.
16. The dashed branch carries "Skipped" and its reason; the other steps show done marks.
17. The "needs you" status tag and the question card share the same wording about the live test; the question card has exactly two buttons.
18. The logs row "Write to send list" is pressed; its Output tab is active and its table has three rows.
19. Group tags on the canvas match the tags in the logs.
20. At rest there are no loading placeholders and no step in running state.
