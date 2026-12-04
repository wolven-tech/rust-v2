# Team Run Waterfall

Source item: affectUI Pro `screens/agent-executions` (functional reference only; see README).

## Purpose
A full-page view of every run a team of agents has made, drawn as one waterfall on a shared time axis. Each run is a row; its bar shows when it started, how long it has taken or is taking, and where it stands. A side panel opens the run in focus so a person can approve it, retry it or follow its handoffs without leaving the list. Used to see at a glance which agent is busy, which run is waiting on a person, and which run has failed.

## Data
| Field | Type | Meaning |
|---|---|---|
| `title` | string | Name of the team, shown in the page head. |
| `agents` | Agent[] | The members of the team. Each has an identity, a display name, a distinguishing colour for its mark and bars, and the model it runs on. |
| `runs` | Run[] | Every run in the window. Each has a title, the agent that owns it, the trigger that started it, a start and an end time (epoch ms), and a status. |
| `now` | number, optional | The present moment, epoch ms. Defaults to the host clock. Drives the now line and every "so far" figure. |
| `defaultOpen` | string or null, optional | Identity of the run that opens in the side panel when the screen starts. Null or absent: panel closed. |
| `onApprove` / `onReject` | (run) => void, optional | Decision on a run that is waiting on a person. Their presence makes the approve and reject controls appear. |
| `onRetry` | (run) => void, optional | Retry a failed run from the side panel. |
| `onRunNow` | () => void, optional | The run-now control in the page head. |
| `loading` | boolean | Greys the rows, bars and panel and shows no live figures. |
| `empty` | boolean | Nothing has run yet. The waterfall is replaced by a note. |
| `workspace` | string | Name of the workspace in the sidebar. |
| `onNavigate` | (label: string) => void, optional | Called with the label of a sidebar item when it is chosen. |
| `className` | string, optional | Extra class on the root. |

Run status is one of: `done`, `running`, `waiting`, `failed`, `queued`. A run with status `waiting` is blocked on a person; a run with status `failed` carries a reason the panel shows. A run's **blocked-by** text names what it waits for, for example a pending decision or an upstream run.

Run identity persists across updates. Row order and bar placement follow the data, so a run that changes status keeps its row.

## Anatomy
In reading order, left to right and top to bottom:

1. **Sidebar (leading edge):** workspace name with a collapse control; a search field; a main menu of four to five sections (overview, agents, executions, workflows, tools) with the current section marked; the signed-in person at the foot. A separator at its trailing edge allows the width to be dragged.
2. **Page head:** the team name as the heading; a live indicator that reads as on while the clock is ticking; a run-now control at the trailing side.
3. **Runs list (leading part of the content area):** one row per run, in start order. Each row shows, from left to right: the owning agent's mark and name, the run title, a progress figure when running, and a bar on the shared time axis. A waiting run shows a "needs you" tag; a failed run shows a "failed" tag.
4. **Time axis:** a row of clock labels across the top of the waterfall, spanning the visible window. A vertical now line runs through the waterfall at the present moment.
5. **Waterfall bars:** one bar per run, positioned from its start to its end (or to `now` while still open). A queued run is a faint marker at its scheduled start with no length yet.
6. **Run panel (trailing side, resizable):** opened by choosing a row or by `defaultOpen`. Tabs across the top list open runs; each tab has a close control. Below: the run's title, owning agent and model, status word, start time, elapsed time, trigger, total cost and token count; a steps list with a count of finished steps out of total; a handoffs list linking to other runs.
7. **Decision strip (inside the panel, only for waiting runs):** a short statement of what is waited on, with approve and reject controls.
8. **Status line:** a polite live region at the foot of the runs list that announces changes in counts.

## States
- **Sample data:** the normal state. Rows, bars, now line and a panel open on the default run.
- **Loading:** rows and bars are greyed with no live figures; the panel shows placeholder text; the page head controls stay present but inert.
- **Empty:** the waterfall region is replaced by a short note that nothing has run yet. The page head and sidebar remain.
- **Run queued:** the row shows the word queued and a start time that is in the future. The bar is a marker, not a span.
- **Run running:** the bar lengthens with `now`; the progress figure rises; the bar carries a continuous sheen; the agent mark holds a gentle twinkle.
- **Run waiting:** the row carries the "needs you" tag; the panel shows the decision strip with approve and reject.
- **Run done:** the bar stops at its end time; the elapsed figure is fixed.
- **Run failed:** the row carries the "failed" tag; the panel shows the failure reason and a retry control if `onRetry` is supplied.
- **Panel closed:** the content area takes the full width; the time axis still spans the whole area.
- **Panel open on a run outside the visible window:** the run's time is pinned to the nearest edge of the axis, and the panel still shows its true times.
- **Run whose agent no longer exists:** the row shows the run with a neutral mark and the owning name as text.
- **Reduced motion:** every sheen, twinkle and entrance is off; live values still update.

## Interactions
- **Pointer, run row:** opens the run in the panel. Choosing an already open run closes its panel.
- **Pointer, panel tab:** brings that run into focus.
- **Pointer, close on a tab:** closes that run's tab; if it was the focused run, focus moves to the next open tab, or the panel closes when none remain.
- **Pointer, approve / reject / retry:** calls the matching handler once with the run.
- **Pointer, handoff row inside the panel:** opens the handoff's target run in a new panel tab.
- **Pointer, run-now control:** calls `onRunNow`.
- **Pointer, sidebar item:** calls `onNavigate` with its label.
- **Pointer, separator:** drags to resize the sidebar or the run panel, within a minimum and maximum width.
- **Keyboard, Tab:** moves through the sidebar, the page head controls, the runs list as one stop, the panel tabs and their close controls, the panel's controls, and the handoffs.
- **Keyboard, Up / Down arrows inside the runs list:** move the selection one row. (Within the list, the list is one stop in the tab order.)
- **Keyboard, Home / End inside the runs list:** move to the first or last run.
- **Keyboard, Enter on a row:** opens the run in the panel. Enter again on the same open run folds the panel away.
- **Keyboard, Escape inside the panel:** closes the focused run's panel, and focus returns to that run's row.
- **Keyboard, Enter on approve / reject / retry:** calls the handler.

## Motion (functional)
- A newly appearing run's bar grows from its start to its current end.
- Running bars carry a sweeping sheen and a gently breathing leading edge. Paused or reduced-motion states hold them still.
- The agent mark twinkles while its run is running.
- The now line moves with `now`.
- Approving or retrying a run starts the runs queued behind it, and their rows update in order.
- Opening and closing the panel slides it in from its edge.
- When a row's status changes, its tag crossfades.

## Accessibility
- The runs list is a list; each row is a single named control. Its accessible name includes the run title, owning agent, status word, progress figure when running, start time and what it is blocked by, if anything.
- The bars repeat what the rows say and are hidden from assistive technology.
- Runs waiting on a person are announced politely when they appear or change.
- Focus rings show for keyboard focus only.
- Closing the open run returns focus to its row.
- The panel's tabs form a tab list; each tab is named by its run title.
- Status is always expressed as a word, never by colour or mark alone.
- All motion stops under reduced motion.

## Responsive
- Wide: sidebar, runs list with its waterfall, and run panel sit side by side. The panel is resizable.
- Narrower: the runs list's names column is slimmed; the waterfall keeps its full width.
- Phone width: the sidebar becomes a sheet opened from the page head. Only the words "needs you" and "failed" keep their tags beside the row title; other tags collapse. The run panel becomes a full-width view over the list.
- Long lists: only the rows in view are rendered once the list passes a sizeable count, so a long history still scrolls smoothly.
- The page never scrolls sideways at any width; the waterfall scrolls inside its own region if its window is wider than the area.
- Dark mode follows the host: the theme switches when an ancestor carries the dark marker.

## Composition hints
Sidebar with collapse; search field; section menu; resizable split panes; tab list with close buttons; timeline axis with clock labels; bar chart on a time axis; status tag; progress readout; avatar-style agent mark; tag list; key-value grid; steps list; handoff list; decision strip with approve and reject; live region; skeleton placeholders; empty-state note.

## Acceptance checks
1. With sample data, the runs list shows each run in start order, one bar per run on a shared axis, and a vertical now line.
2. Choosing a run row opens its panel with the run title, agent, status word, start, elapsed time, trigger, cost, steps and handoffs in that order.
3. Choosing the same open run again closes its panel; the content area then takes the full width.
4. A run with status `waiting` shows the "needs you" tag, and its panel shows the decision strip with approve and reject. Activating approve calls `onApprove` once with that run.
5. A run with status `failed` shows the "failed" tag and its panel shows the failure reason. Retry appears only when `onRetry` is supplied.
6. Advancing `now` lengthens the bar of every running run and leaves done runs unchanged.
7. A queued run shows a marker, not a span, and its start is in the future.
8. Passing `loading` greys rows and bars, removes live figures and shows no figures in the panel.
9. Passing `empty` replaces the waterfall with the note and keeps the page head and sidebar.
10. Tab order visits the sidebar, page head controls, the runs list as one stop, then the panel tabs and controls. Home and End in the list move to the first and last run.
11. Escape inside the panel closes it and returns focus to the run's row.
12. A run whose start lies outside the visible window keeps its time pinned to the nearest axis edge.
13. Under reduced motion, no sheen, twinkle or slide is animated; the final state is shown at once.
14. At phone width there is no horizontal page scroll; the sidebar is reachable as a sheet and only "needs you" and "failed" tags keep their labels beside titles.
15. `defaultOpen` set to a run identity opens that run's panel on first render; an identity not in `runs` opens nothing.

## Amendment: structure and demo

**Archetype: sidebar, runs list with a time-axis waterfall, and a run panel.** The page is one full-height frame: the sidebar fills the leading side, the content area fills the rest. Inside the content area, the runs list and waterfall share a horizontal split with the run panel on the trailing side. The panel is open at rest.

**Parts that must exist**
- Sidebar: workspace name, search field, the five section items, and the signed-in person at the foot.
- Page head: team heading, a live indicator, and a run-now control.
- Runs list: one row per run, showing agent mark and name, run title, a progress figure when running, and the time-axis bar. Tags for waiting and failed runs.
- Time axis with clock labels and a now line.
- Run panel: tab list of open runs with close controls; run header; key-value grid; steps list with a finished-of-total heading; handoffs list.

**Demo data (our own names and values):**
- Team: "Release desk".
- Agents: four members named "Planner", "Writer", "Checker" and "Publisher", each with its own mark colour and a model name.
- Runs, eight in all, in start order:
  - "Draft release notes" (Writer, running, progress around half).
  - "Check changelog links" (Checker, done).
  - "Summarise merged pull requests" (Planner, done).
  - "Compose announcement" (Writer, queued, starts shortly after `now`).
  - "Approve publish window" (Planner, waiting, blocked by a pending decision).
  - "Build preview site" (Publisher, failed, with a failure reason).
  - "Notify subscribers" (Publisher, queued).
  - "Tag version" (Publisher, done).
- Panel opened by default on "Approve publish window".
- The waiting run's decision text: a plain question about whether to hold the publish window.
- Steps for the open run: three steps, labelled "Read the calendar", "Ask for approval", "Schedule the send", with one finished and one in progress.
- Handoffs for the open run: one link to "Build preview site".

**Visible at rest:**
- Sidebar open with "Overview" or the executions section marked.
- The waterfall with eight rows, one now line, and bars of different lengths.
- Two tags: "needs you" on the waiting run and "failed" on the failed run.
- The run panel open on the waiting run with its decision strip.
- Live indicator on; no loading placeholder; no empty note; no run in motion-only state beyond the normal sheen.

**Acceptance checks (continued)**
16. The gallery demo shows eight rows in start order, with "Approve publish window" selected and its panel open at rest.
17. The "needs you" tag appears on "Approve publish window" and the "failed" tag on "Build preview site" only.
18. The panel shows three steps with a heading reading one of three finished, and a single handoff link to "Build preview site".
19. The sidebar section marked as current is one of the five and matches the overview of the page.
20. At rest there is no loading placeholder, no empty note and no busy state on the list.
21. Choosing "Build preview site" opens a second panel tab beside the first, and its panel shows the failure reason and a retry control only when `onRetry` is supplied.
