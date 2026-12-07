# Assistant Chat With Sidebars

Source item: affectUI Pro `screens/agent-chat-rail` (functional reference only; see README).

## Purpose
A plain assistant chat with web search, for products that have several sections. Chats are grouped by project and can be narrowed to one project. Results the assistant produces open in a work area on the right.

## Data
- `workspace_name`, `account`.
- `section_list`: list of `{ id, entry_label, icon_key }` for the icon column.
- `project_list`: list of `{ id, entry_name }`. `selected_project_id`: a string, or null for all projects.
- `chat_list`: list of `{ id, entry_title, project_id?, is_pinned?, updated_at }`.
- `active_chat`: messages. Assistant messages carry tool activity (for example, web searches) and output files.
- `output_list`: list of `{ entry_name, output_kind: "document" | "sheet" | "folder" | "code", content }`.
- `approval_mode`: `"auto" | "approve"`.
- `is_loading`, `is_empty`.
- Callbacks: `on_navigate(entry_label)` (icons, sidebar items, projects), `on_send`, `on_select_chat`, `on_select_project`, `on_open_output`.

## Anatomy
1. Icon column: the workspace's initial at the top, one icon per section, and the account avatar at the foot. The open section is marked as current.
2. Chat list column: a project switcher at the top (all projects, or one), then pinned chats, then chats grouped under project headings. Chats from one project appear only when that project is selected.
3. Conversation: messages; consecutive web search steps fold into a single line; the answer types in; a stop control ends generation; output files appear as chips. The composer sits at the foot, with the approval-mode control.
4. Work area (right): resizable by dragging its edge. Tabs open outputs. Closing the last tab collapses the area.

## States
- **all projects**: every chat is listed, grouped.
- **one project**: only that project's chats are listed.
- **empty** (`is_empty`): the chat column says there are no chats; the conversation is empty; the work area holds no files. The composer stays, but sending waits.
- **loading** (`is_loading`): placeholder messages and a placeholder work area, as in the Orchestrator Thread's loading state; sending waits.
- **searching**: a tool step is shown folded; expanding it lists the searches.
- **narrow**: the icon column and chat list slide in together as one drawer.

## Interactions
- Tab moves through the icon column, the chat list, the conversation, and then the work area.
- Ctrl or Cmd+K opens search from anywhere.
- Up and down arrows move through the project switcher and menus.
- Escape closes a menu, or the drawer on narrow screens.
- Work area edge: drag to resize; when the edge has focus, arrow keys also move it.
- Enter in the composer sends.

## Motion (functional)
- The drawer slides in on narrow screens.
- Tool steps fold and unfold smoothly.
- Reduced motion: the drawer and folds change without motion.

## Accessibility
- Navigation: the icon column is a named landmark; each icon announces its name on focus and on hover.
- The active section carries the current-page marker.
- The project menu shows the selected project with a check.
- The conversation follows the Orchestrator Thread's accessibility rules (log role, polite updates, busy while streaming).

## Responsive
- The icon column stays on the page; the chat list forms the left part of the main area, separated from the conversation by a draggable edge.
- Narrow screens: the icon column and chat list become a drawer, and the work area becomes a sheet.
- Touch targets are enlarged for touch input.

## Composition hints
Icon rail; project switcher menu; chat list with headings; conversation (plain-chat variant of the thread); tool step group; output chip; resizable work area with tabs; composer with approval-mode control; drawer; skeleton; empty state.

## Acceptance checks
1. Choosing a project shows only that project's chats in the chat list.
2. Chats appear under their project headings in all-projects mode.
3. A group of web searches folds into one line and expands when activated.
4. On a narrow screen, the icon column and chat list appear as one drawer, and Escape closes it.
5. Clicking an output chip opens it in a work area tab.
6. Dragging the work area edge resizes it; the minimum width keeps the tabs usable.
7. With `is_empty` set, the empty note appears and sending stays available.

## Amendment 5: structure and demo

Replaces: none (no earlier amendment in this spec).

**Archetype:** icon rail, chat list column, conversation, and a right work area that holds file previews as tabs.

**At rest (gallery demo):**
- Icon rail: workspace initial, five section icons, account avatar at the foot. One section is current.
- Chat list: project switcher set to all projects. One pinned chat. Three project groups holding three, two and two chats (seven in total). Eight chats listed in all.
- Conversation: four messages (two user, two assistant). The second assistant message holds a folded web-search group of three searches, an answer paragraph, and two output chips.
- Work area open with two tabs: a sheet tab (active) and a document tab. The sheet has a header row, four data rows and four columns. A formula bar above it shows the active cell.
- Composer at the foot with the approval-mode control.

**States at rest:** all projects; search group folded; work area open with the sheet tab active.

**Arrangement:** icon rail, chat list, conversation and work area in one row. The conversation keeps its readable column width; the work area takes the remaining right-hand width.

**Motion, settled frame:** nothing moves. The folded group expands only when activated.

**Checks (continued):**
8. At rest the work area shows the sheet tab active beside the document tab. The sheet has a header row, four data rows, four columns, and a formula bar showing the active cell.
9. Activating an output chip whose tab is already open makes that tab current and adds no tab.
10. At rest the chat list shows one pinned chat above three project headings holding seven chats.
11. At 1280 wide the icon rail, chat list, conversation and work area are visible together, and the conversation holds its readable width.

## Amendment 9: dark theme and narrow widths

Replaces: none.

At the 390px test viewport:
- Output chips in the conversation wrap onto further lines inside the message column. No chip extends past the viewport edge.
- A chip whose file name is too long for one line keeps the file extension visible and truncates the middle of the name. Its accessible name and its title carry the full file name.
- Opening a work-area item presents the work area as a sheet from the bottom edge. The sheet covers the lower part of the viewport and leaves the top of the conversation visible above its top edge. A scrim darkens the conversation behind it.
- The sheet's header row holds the open tabs and a close control. The close control is the first focusable element in the sheet.
- While the sheet is open, the icon column, the chat list and the conversation are inert.
- Closing the sheet, with its close control or Escape, returns focus to the output chip that opened it and removes the inert state.
- The page does not scroll sideways, with the sheet open or closed.

Acceptance checks, continued:
12. At 390px the output chip row wraps inside the message column, and no chip's trailing edge passes the viewport edge (SSR class check, plus a 390px screenshot with no horizontal scroll).
13. At 390px a long file name truncates with its extension visible, and the chip's accessible name carries the full file name (SSR test on the chip markup).
14. At 390px an output chip opens the sheet with a scrim, and the top of the conversation stays visible above the sheet's top edge; the close control is the first focusable element in the sheet (SSR markup, plus a screenshot).
15. While the sheet is open, the icon column, chat list and conversation carry the inert state (SSR markup of the open state).
16. Closing the sheet with its close control or Escape returns focus to the chip that opened it and removes the inert state (interaction test).

## Amendment 10: legend and narrow rest state

**Replaces:** at 390 only, the Amendment 5 "States at rest" item "work area open with the sheet tab active", and Amendment 5 check 8 as it applies at 390. At 1280 and wider, Amendment 5 stands unchanged, including the work area open at rest. Extends Amendment 9 check 16: when the work-area control opened the sheet, closing it returns focus to that control.

**Phone rest state (390, work area closed, drawer closed)**
- Top bar: one row across the full width, holding in order the drawer control (named "Open navigation"), the title of the chat on screen, and the work-area control at the trailing end. A long title truncates at its end with an ellipsis; its full text is carried by the element's title.
- Conversation region: fills the space between the top bar and the composer and scrolls on its own. At rest it sits at the newest message, so that message's last line is fully visible above the composer's top edge.
- Composer: at the foot and fully inside the viewport, with its approval-mode control and send control visible. The conversation region's bottom edge equals the composer's top edge, so neither covers a message.
- Message column: its width is the viewport minus equal gutters on both sides.
- Icon column and chat list: closed. They are neither visible nor focusable until the drawer control opens them.
- No sheet, scrim or inert state at rest.

**Work-area control (phone width only)**
- Shown when `output_list` has entries or a tab is open. Hidden otherwise.
- Accessible name: "Work area" followed by the count of `output_list` entries.
- `aria-expanded` is false at rest, and `aria-controls` names the sheet.
- Activating it opens the sheet on the last active tab, or on the first output when no tab was active. The sheet follows the Amendment 9 rules.
- Its touch target is enlarged, as the base Responsive rule requires.
- Not rendered at 1280 and wider.

**Acceptance checks (continued)**
17. At 390 with the work area and drawer closed, the markup holds the top bar, conversation region, composer and work-area control, and no open sheet, scrim or inert state.
18. At 390 at rest, the last line of the newest message and the whole composer, including its approval-mode control, lie inside the viewport, and the conversation region's bottom edge equals the composer's top edge (390 screenshot plus bounding-box check).
19. The work-area control renders at 390 when `output_list` is non-empty and does not render when it is empty and no tab is open. Its accessible name carries the count, and `aria-expanded` is "false" at rest (SSR markup in both data states).
20. At 390 activating the control opens the sheet on the last active tab, or on the first output when none was active. Closing the sheet returns focus to the control (interaction test).
21. At 1280 and wider the work-area control is absent from the markup, and check 8 holds: the sheet tab is active beside the document tab at rest.
