# Agent Folder Browser

Source item: affectUI Pro `components/agent-finder` (functional reference only; see README).

## Purpose
Lets a person browse a multi-agent run the way they browse files in a desktop file manager. Each agent is a folder, its subagents sit inside it as folders, and every document an agent produced or a tool call exchanged is a file. Opening a file shows what was sent to the tool and what came back. Suits a person who wants to find "what did the Writer send, and what did it get back" without reading a timeline.

## Data
Top-level prop: `agents`, the agents of the run shown as the folder at the top of the window.

| Field | Type | Meaning |
|---|---|---|
| `agents` | FinderAgent[] | The top folder's contents. Each entry is a folder. |
| `FinderAgent.id` | string | Identity that persists across updates. |
| `FinderAgent.name` | string | Folder label. |
| `FinderAgent.status` | `"running" \| "waiting" \| "failed" \| "done" \| "idle"`, optional | Shown as a small tag on the folder and in the details pane. `idle` shows no tag. |
| `FinderAgent.progress` | number 0 to 1, optional | Bar under a running agent's folder. Without it, the bar shows an indeterminate shimmer. |
| `FinderAgent.model`, `logo`, `task`, `tokens`, `cost`, `updated` | optional | Shown in the list columns and the details pane. `model` and `tokens` are dropped first when space is short. |
| `FinderAgent.children` | (FinderAgent \| FinderFile)[] | The folder's contents. Subagents are listed first, then documents, like a file manager that sorts folders on top. |
| `FinderFile` | object | `{ id, name, type?, logo?, tool?, detail?, size?, duration?, updated?, failed?, request?, response? }`. A file is one tool call or one produced document. |
| `title` / `subtitle` | string | Name of the top folder and a line under it: when the run started and how long it has run. |
| `defaultView` | `"icons" \| "list"` | Starting layout. Defaults to icons. |
| `onOpen` / `onOpenFile` | `(agent) => void` / `(file, agent) => void` | Fired when a folder or a file is opened. |
| `onSelect` | `(agent \| null, file?) => void` | Fired when the selection changes. A selected file reports the agent it belongs to. |
| `onAction` | `(action, agent, file?) => void` | Fired when an item is picked from its context menu. Actions: open, info, quick-look, pause, start, restart, duplicate. |
| `onArrange` | `(positions, folder \| null) => void` | Fired when icons are dragged to new positions in a folder. Positions are one coordinate pair per item, in the content area's own space. |
| `className` | string, optional | Extra class on the root. |

The component never calls the host for data. It renders whatever `agents` it is given, and re-renders when the host changes it.

## Anatomy
The window, top to bottom:

1. **Title bar.** Back and forward controls, the current folder's name and its subtitle line, a view switch (icons or list), and a search field.
2. **Content area.** Shows the children of the current folder. In icon view, items sit on a free grid and can be moved. In list view, items are rows in a table.
3. **Details pane.** Beside the content area on wide containers, below it on narrow ones. Shows a large glyph, the selected item's name, a one-line summary, and an information block: status, model, tokens, cost, duration, as present.
4. **Path bar.** Along the bottom: the breadcrumb of folders from the top folder to the current one, then the item count.
5. **Quick Look overlay.** Opened on a file. A panel over the window with the file's name, its kind and size, a **Request** block and a **Response** block (both as preformatted text), and a footer with the tool name, the duration and the outcome word.

Item parts:
- **Folder item:** folder glyph, a status tag (dot and colour, omitted when idle), a progress bar when running, the name below. In list view, the same parts become a row: name with a disclosure marker for folders with children, status, model, tokens.
- **File item:** document glyph (or the tool's logo when given), the name below. In list view: name, kind, model or tool, size.

## States
- **Top level, nothing selected:** the details pane shows the top folder's summary.
- **Folder selected:** the details pane shows the folder's name, the count of its subagents and documents, and its information block.
- **File selected:** the details pane shows the file's name and kind, and the outcome of the call.
- **Running agent:** status tag reads running; progress bar fills with `progress`, or shimmers when `progress` is absent.
- **Waiting agent:** status tag reads waiting. No progress bar is forced.
- **Failed agent or file:** status tag reads failed. A file with `failed` set shows its outcome as failed in Quick Look and in list view.
- **Idle agent:** no status tag.
- **Empty folder:** the content area shows a single line saying the folder is empty; the path bar still shows the count of zero.
- **Quick Look open:** overlay over the window; the window behind it stays visible and keeps its selection.
- **Icons moved:** positions differ from the default grid; `onArrange` fires with the new positions.
- **Search with no match:** the content area shows a no-results line; clearing the field restores the folder.

Transitions: opening a folder replaces the content area and updates the title bar and the path bar together. Back and forward move through the folders already visited in this session.

## Interactions
- **Pointer, single click on an item:** selects it. Details pane updates. `onSelect` fires.
- **Pointer, double-click on a folder:** opens it. `onOpen` fires.
- **Pointer, double-click on a file:** opens its Quick Look. `onOpenFile` fires.
- **Pointer, drag of an icon in icon view:** moves it; on release `onArrange` fires with the new positions.
- **Pointer, right-click (or long-press on touch):** opens the context menu for the item. Picking an entry fires `onAction`.
- **Pointer, click on a breadcrumb segment:** navigates to that folder.
- **Pointer, click on the view switch:** toggles between icon view and list view. Selection is kept.
- **Keyboard, Tab:** moves focus to the title bar controls, then the content area, then the details pane.
- **Keyboard, arrow keys in icon view:** move the single focus point across the grid. The content area is a listbox with one item in the tab order.
- **Keyboard, arrow keys in list view:** move through rows. Right arrow on a folder row expands it; left arrow collapses or moves to the parent row. The list is a tree grid.
- **Keyboard, Enter:** same as double-click on the focused item: opens a folder or Quick Look for a file.
- **Keyboard, Space:** opens Quick Look for the focused file. Closes Quick Look when it is open.
- **Keyboard, Esc:** closes Quick Look; with no overlay open, moves up one folder.
- **Keyboard, Cmd/Ctrl+F or typing in the search field:** filters the current folder's items by name.
- **Keyboard, Backspace or the back control:** returns to the previous folder.

Selection is single or none. Only Space and Esc on Quick Look were confirmed on the live demo; the other keyboard bindings above come from the API reference wording and are not verified against the demo. Modifier-key multi-select is not described by the reference and is not specified here.

## Motion (functional)
- Running progress bars grow smoothly toward `progress`.
- Absent `progress` on a running agent shows a slow shimmer on its bar.
- Opening a folder animates the content swap only when reduced motion is off; otherwise the swap is instant.
- Quick Look opens and closes with a short fade; reduced motion makes it instant.
- Icon movement after a drop settles without bounce.
- With reduced motion requested: progress bars update without easing, shimmer is off, and all transitions apply instantly.

## Accessibility
- The content area is a listbox in icon view and a tree grid in list view. Only one item is in the tab order at a time; arrow keys move focus within it.
- Each item's accessible name includes its name, its status word when present, and what it holds, for example "Writer, waiting, 2 subagents, 1 document".
- Status is expressed as a word in the accessible name. The colour tag alone never carries status.
- A running progress bar exposes its value as a percentage when `progress` is given; when absent it is labelled as in progress, without a value.
- Breadcrumb segments are a navigation landmark with the current folder marked as current.
- Quick Look is a dialog with focus moved into it on open and returned to the file on close. Request and Response blocks are labelled and scroll independently.
- Status changes on a visible item are announced politely, with the item's name and new status word.
- The context menu is reachable by keyboard (Menu key or Shift+F10) and by the item's own disclosure control.

## Responsive
- Wide containers: content area and details pane side by side; icon view uses a multi-column grid.
- Narrow containers: details pane moves below the content area; the path bar stays visible.
- Phone width: the icon grid holds three items per row. Touch long-press opens the context menu. Quick Look fills the container.
- Long names wrap to two lines under an icon in icon view and end in an ellipsis when they exceed two lines. In list view they end in an ellipsis on one line.
- Columns in list view drop in this order as width shrinks: model first, then tokens, then size. Name and status are never dropped.
- The window never causes horizontal page scroll; it scrolls inside its own container if its content is larger.
- Theme-aware: follows the host's light or dark setting.

## Composition hints
Window frame with title bar, segmented view toggle, search field, icon grid, table with tree rows, status tag, progress bar, details pane with an information list, breadcrumb, context menu, dialog for Quick Look, preformatted text blocks, file-kind glyph, folder glyph.

## Acceptance checks
1. Rendering with the sample `agents` shows the top folder's children as icons in one row with the first folder selected by default.
2. Double-clicking a folder opens it, the title bar and path bar update, and `onOpen` is called with that agent.
3. Selecting a document and pressing Space opens Quick Look showing a Request block, a Response block and a footer with tool name, duration and outcome word.
4. Pressing Esc with Quick Look open closes it and returns focus to the document; pressing Esc again moves up one folder.
5. Switching to list view keeps the selection and shows Name, Status, Model, Tokens (and Size for documents) as columns.
6. At phone width, the icon grid shows three items per row and no horizontal page overflow occurs.
7. A running folder with `progress` set shows a bar filled to that fraction; the same folder without `progress` shows a shimmer and no fill value.
8. The accessible name of a waiting folder contains the word "waiting" and its child count.
9. Dragging an icon in icon view fires `onArrange` with positions for every item in that folder.
10. Under reduced motion, opening a folder and opening Quick Look apply without animation.
11. An empty folder shows the empty line and a count of zero in the path bar.
12. Search narrows the current folder by name; clearing it restores all items.

## Amendment: structure and demo

**Archetype: file-manager window.** A single window with a title bar, a content area and a details pane, a path bar along the bottom, and a Quick Look overlay for documents. The window is shown on a neutral backdrop, with the content area holding the icon grid.

**Gallery demo data (our own names and values):**
- Top folder "Release 2.4", subtitle "Started this morning · running for 2 h 5 min".
- Six children at the top level:
  - "Planner": running, progress partway through, two subagents, two documents, Claude-family model.
  - "Coder": running, progress partway through, no subagents.
  - "Writer": waiting.
  - "Reviewer": failed.
  - "Publisher": done.
  - "Support Agent": idle (no status tag).
- Planner's children: subagents "Researcher" (done, with three documents) and "Spec Writer" (done); documents "Brief.pdf" (tool: a document-creation tool, Succeeded, 212 KB) and "ISSUE-482.json" (tool: an issue-tracker read, 6 KB).
- Quick Look sample on "Brief.pdf": Request block holds a short JSON object with a parent and a title; Response block holds a five-line numbered plan; footer shows the tool name, a duration in seconds, and "Succeeded".
- Details pane for "Planner": one-line summary, information block with status, model, tokens 51,954 (sample), and cost.

**Visible at rest:** icon view of the top folder with all six folders, two with progress bars, one with status tag waiting, one with failed, one with no tag; the path bar reading the top folder with six items; the details pane summarising the top folder; no Quick Look open.

**Interactive checks in the gallery:** double-click Planner to open it; list view toggle; select Brief.pdf and press Space to open Quick Look; Esc closes it.

**Acceptance checks (continued):**
13. The gallery top level shows six folders in icon view; the Support Agent folder carries no status tag.
14. Opening Planner shows its two subagent folders before its two documents.
15. The list view of Planner shows the Brief.pdf row with a size and the ISSUE-482.json row with a tool name in the model column.
16. The Quick Look footer for Brief.pdf names the tool and shows the outcome word "Succeeded".
17. The path bar inside Planner shows the top folder followed by Planner, with a count of four items.
