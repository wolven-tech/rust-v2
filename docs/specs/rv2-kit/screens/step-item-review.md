# Step Item Review

Source item: affectUI Pro `screens/agent-step-inspector` (functional reference only; see README).

## Purpose
A screen for opening one step of an agent run and reading it item by item. For each item the step handled, the reader sees what came in, what the agent did with it, what it produced, and what went wrong if anything did. It answers "why did this item come out this way?" without re-running the whole workflow, lets the reader ask the agent about a single item, re-run a step for one item or for all of them, and compare the current output with the previous run.

## Data
| Field | Type | Meaning |
|---|---|---|
| `run_title` | string | Name of the run, shown as the page heading. |
| `run_stamp` | string | Run number and start time, shown under the heading. |
| `steps` | Step[] | Ordered steps of the run. Each is a tab. |
| `default_step` | string | Key of the step open at start. Falls back to the first step. |
| `loading` | boolean | Placeholder lines replace the step's content. |
| `empty` | boolean | The run has not happened yet; the screen says so and offers to run the step. |
| `workspace` | string | Name shown in the sidebar header. |
| `on_rerun` | (step, item \| null, note?) => void | Called when a step runs again. `item` is null when every item reruns. `note` carries the reader's instruction for what should differ. |
| `on_ask` | (step, item, question) => void | Called when a question is asked about an item. The host streams the answer back into the screen. |
| `on_navigate` | (label) => void | Called with the label of a sidebar entry. |
| `class_name` | string, optional | Extra class on the root. |

Step:

| Field | Type | Meaning |
|---|---|---|
| `key` | string | Identity of the step. |
| `label` | string | Tab name. |
| `status` | `"done" \| "needs_fix"` | Whether the step is clean or has items needing a fix. |
| `items` | Item[] | Rows of the step's item list. |
| `model_tag` | string, optional | Model that performed the step. |
| `activity` | Activity[] | What the agent did, in order. |

Item:

| Field | Type | Meaning |
|---|---|---|
| `key` | string | Identity of the item across updates. |
| `title` | string | Item name; wraps in the list and in the item title. |
| `size_label` | string, optional | Small measure beside the title, e.g. a length. |
| `flag` | string, optional | When present, the item needs a fix; the text says why and is shown under its output. |
| `input` | Field[] | What came in: named values, e.g. a brief. |
| `output` | Output | What the step produced: a body, a size measure, and an optional flag. |
| `previous_output` | Output, optional | The last run's output, used for comparison. |

Activity: `{ label, duration_ms, source?, note?, why? }`. `why` is optional; when given, a button reveals the reasoning behind that action. Durations under one second read in milliseconds; above, in seconds.

## Anatomy
Three columns on wide widths, read left to right:

1. **Sidebar (collapsed by default):** workspace name, search trigger, main-menu entries and the account entry. Expandable.
2. **Main area:**
   1. Header: the run title, run stamp, and a Re-run step control at the trailing edge.
   2. Step tabs: one tab per step, each with its name and status word ("done" or "needs a fix").
   3. Step panel, split into two parts with a draggable separator:
      - **Item list:** a heading with the step name, then a listbox of items. Each row shows title, size label and, when flagged, a "Needs a fix" badge.
      - **Item detail:** heading with the item title, then three regions in order:
        - **Input:** the item's named input values.
        - **What the agent did:** the model tag in the heading, then the activity list. Each row shows the action, its duration and a source or note. Rows with a reason show a "Why" button.
        - **Output:** heading with a "Compare with" control naming the previous run's number, the output body, its size measure, the flag text when present, and two actions: "Ask why" and "Re-run".
   4. Ask form at the foot of the detail: a single text field with a placeholder naming the item, and an Ask button.
3. **Top bar of the preview:** data switch (sample, loading, empty), layout switch (inset or flat shell), theme switch, and action group for copying a prompt into an AI tool. These are demo controls, not part of the screen the implementer builds.

Demo-independent behaviour is specified below. The preview toolbar is not part of the component.

## States
- **Steps, normal:** tabs show status words; the open step's panel is visible.
- **Step done:** no flag badges in the list; no flag text in the output.
- **Step needs a fix:** the tab says so; flagged items carry a badge in the list and a reason line under their output.
- **Item selected:** its row is marked in the list and its detail is shown.
- **Loading:** placeholder lines replace the list rows, the input values, the activity rows and the output body. The heading text stays. Placeholders do not animate under reduced motion.
- **Empty (run not yet happened):** the step panel shows a short statement that the run has not happened and a Run step control. Tabs remain visible.
- **Re-run in progress for one item:** the step's activity rows replay in order; the row at work is marked; the output is replaced when the run completes.
- **Re-run in progress for all items:** the same, for every item, one after another.
- **Answer streaming:** the answer to an "Ask" question arrives a few words at a time below the question; the form is cleared when the answer completes.
- **Long list:** rows outside the visible window are not rendered; the list keeps its scroll position.
- **Compare view:** the output body shows the previous run's text with removed words struck through and added words marked as new; the comparison is read field by field.

## Interactions
- **Pointer, step tab:** opens that step. The list resets to its first item unless the item key still exists in the new step.
- **Pointer, item row:** opens that item in the detail.
- **Pointer, separator:** drags the list width. A double click returns it to its default width.
- **Pointer, Why button:** reveals the reason for that activity row; a second press hides it.
- **Pointer, Compare control:** switches the output to the comparison view; pressing again returns to the current output.
- **Pointer, Ask why:** pre-fills the question with a standard "why" prompt for that item and submits it through `on_ask`.
- **Pointer, Re-run (item):** calls `on_rerun(step, item)`.
- **Pointer, Re-run step (header):** calls `on_rerun(step, null)`.
- **Ask form:** submitting calls `on_ask(step, item, question)`. Empty submissions do nothing.
- **Keyboard, Tab:** moves through the step tabs as one stop (arrow keys move between them), then the list, then the detail controls in reading order, then the ask field.
- **Keyboard, Home / End:** in the step tabs, goes to first and last step; in the list, goes to first and last item.
- **Keyboard, Up / Down arrows in the list:** moves to the item above or below; the detail follows at once.
- **Keyboard, Page Up / Page Down in the list:** moves a screenful.
- **Keyboard, Enter or Space on an item row:** opens it as the detail. On narrow screens, focus moves to the detail's back control.
- **Keyboard, separator with focus:** Left and Right arrows change the list width; Shift makes the step bigger; Home and End go to the smallest and largest width.
- **Escape:** on narrow screens, returns from the item detail to the list and restores focus to the row.

## Motion (functional)
- Each step of the agent's activity has a time bar on one shared axis for the whole step, so the longest step reads as the widest bar.
- When an item re-runs, its activity rows replay one by one; each bar grows in, and the row at work carries a subtle live indicator.
- The agent mark beside an answer twinkles while the answer streams. Answers arrive a few words at a time.
- Reduced motion: no replay, no shimmer, no twinkle. Results appear at once.

## Accessibility
- The steps are a tab list; the items are a listbox. Each is a single Tab stop, with arrow-key navigation inside.
- Every list row's accessible name includes the item title, its size label and, when present, the word for needs-a-fix.
- An empty field reads "Empty" rather than leaving a gap.
- Long names wrap; where truncation applies in the list, the full name is in the row's title.
- A step needing a fix is named so in the tab's accessible name. An item needing a fix states its reason under its output, as text, not colour alone.
- Changed fields in the comparison view are announced as changed, with their new and old values.
- Answers, re-run starts and re-run results are announced through a polite live region.
- Focus rings show for keyboard focus only. The question field indicates focus by its edge, not a ring.
- Names and body text take their text direction from content.
- Reduced motion disables all replay and streaming animation.

## Responsive
- **Wide (sidebar folded):** the list takes a fixed default width and the detail takes the rest, with the whole panel centred at a maximum width.
- **Resizing:** the separator clamps the list to a minimum and maximum width; the detail keeps a minimum width. Sizes come from the component, not from the host.
- **Narrow (below the tablet breakpoint):** the list and detail take turns. Choosing an item opens the detail with a back control beside its title; Escape or the back control returns to the list.
- **Phone width:** the page never scrolls sideways. The step tabs scroll inside their own strip. Long titles wrap.
- Theme-aware: follows the host's light or dark setting.

## Composition hints
Tabs with status, listbox with rows, badge, separator, disclosure for reasons, activity list with time bars, comparison text with inline additions and removals, live region, text field with submit control, collapsible sidebar, responsive two-pane layout, duration formatter.

## Acceptance checks
1. With a step holding three items and the last flagged, the flagged row shows the needs-a-fix badge and its output shows the reason text under it.
2. Choosing an item in the list updates the detail's heading, input, activity and output together.
3. Pressing Re-run on an item calls `on_rerun(step, item)` with `note` absent; pressing Re-run step calls it with `item` null.
4. Submitting the ask field with text calls `on_ask(step, item, question)` with the typed question; submitting an empty field calls nothing.
5. Pressing Compare switches the output to the comparison view; struck-through removals and marked additions match the previous and current text.
6. Arrow keys move through the items and the detail follows at once; Page Down moves a screenful.
7. The separator resizes the list with arrow keys, and Home or End jumps to its limits.
8. With `loading` true, the list rows, input values, activity rows and output body are replaced by placeholders and the heading remains.
9. With `empty` true, the step panel states that the run has not happened and offers a Run step control; the tabs remain.
10. At phone width there is no horizontal page overflow; the list and detail take turns, and Escape returns from the detail to the list.
11. Under reduced motion, a re-run result appears at once with no replay.
12. A row's accessible name contains its title and, if flagged, the needs-a-fix word.
13. Durations under one second read in milliseconds and above in seconds.

## Amendment: structure and demo

**Archetype:** a run inspector. A heading strip sits at the top; a row of step tabs follows; below, a two-pane panel with an item list on the leading side and the item detail on the trailing side.

**Demo data (ours):**
- Run: "Weekly content posts", run number 1284, a Monday morning start.
- Five steps: "Every Monday" (done), "Read ideas" (done), "Write post" (needs a fix, selected at rest), "Check post" (needs a fix), "Save to sheet" (done).
- The "Write post" step lists three items: "Brewing at home: 3 mistakes", "Meet the roaster", "Holiday gift guide". The last carries a needs-a-fix flag: its output is over the length limit for the channel.
- The open item, "Holiday gift guide", has input "brief" with a sentence of gift ideas under a price. Its activity list has four rows: looking at past posts, reading a brand voice document, reading a list of ideas, planning, and writing; the planning row has a Why button. Read rows are short; planning and writing rows are longer.
- Output: a post body, a size measure in characters, and the flag text stating the limit, with "Ask why" and "Re-run" actions.
- Compare control names the previous run's number.

**Visible at rest:** the run heading and step tabs; three items in the list with one flagged; the item detail for the flagged item with its three regions; the ask field with its placeholder naming row four; the sidebar folded.

**Acceptance checks (continued)**
14. At rest the "Write post" tab is open and reads as needing a fix; the flagged row is "Holiday gift guide" and it is the selected row.
15. The Why button sits only on the planning activity row, and pressing it reveals a reason.
16. The output's flag text states the limit and sits under the output body.
17. The ask field's placeholder refers to the open item's row number (4).
18. The tab order reaches the steps as one stop, then the list, then the detail controls, then the ask field.
19. Sidebar starts folded; expanding it does not change the step panel's selected item.
