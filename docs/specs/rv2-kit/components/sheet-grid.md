# Sheet Grid

Source item: affectUI Pro `components/data-table` (functional reference only; see README).

## Purpose
An editable, spreadsheet-style table for small datasets that people keep up by hand: tools, vendors, budgets, contacts. Users select cells and ranges, edit in place, move data in and out of spreadsheets through the clipboard, undo mistakes, and sort.

## Data
- `grid_heading` (text): panel heading; also the grid's accessible name.
- `grid_heading_icon` (node, optional).
- `grid_columns` (Column[]): each column has
  - `column_key` (text)
  - `column_label` (text)
  - `column_icon` (node, optional)
  - `column_width` (number, optional): a width hint; a column never shrinks below its minimum
  - `column_kind` (`"title" | "tag" | "link" | "number" | "text"`)
  - `cells_editable` (boolean, optional, default true)
  - `tag_choices` (text[], for tag columns; a fixed set of choices)
  - `number_format` (for number columns; default groups digits and uses a true minus sign)
- `grid_rows` (Row[]): starting rows. Each row has `row_id`, an optional `row_logo` (node or URL), and one value per column key.
- `tag_tones` (map of tag text to tone): tones are `info | brand | highlight | positive | caution | muted`.
- `read_only` (boolean, default false): when true, selection and copy remain but editing, paste, delete and add-row are removed.
- `on_rows_change(rows)`: receives every row after any edit, paste, clear, delete, undo or redo.
- `on_checked_change(row_ids)`: receives the ids of the checked rows.
- `extra_class` (text, optional).

## Anatomy
Reading order:
1. Panel header: heading icon and heading.
2. Column header row. Every header is a sort control with a direction indicator. Rows open with a checkbox column.
3. Body: one row per record. Tag cells show chips; link cells show their target text; number cells show grouped digits; title cells may carry a logo ahead of the text.
4. Footer action: an "Add row" control.
5. The active cell and the selected range appear as outlines drawn over the cells.

## States
- Idle: no cell active.
- Active cell: one cell shows the focus outline.
- Range selection: a rectangle of cells is selected; the anchor is the active cell.
- Editing: the active cell hosts an input. The prior value is retained until the edit is committed.
- Read-only: cells can be selected and copied but not changed. Add-row is hidden.
- Sorted: one column shows an ascending or descending indicator.
- Checked rows: the header checkbox reads checked, unchecked, or mixed when only some rows are checked.
- Empty: no rows; the body holds only the add-row control. (Spec choice.)

## Interactions
Pointer:
- Click a cell: makes it active. Drag across cells: selects a range.
- Double-click a cell: begins editing.
- Click a column header: sorts by that column; repeated clicks flip the direction.
- Click a row checkbox: toggles that row. The header checkbox toggles every row.
- Click "Add row": appends an empty row and activates its first cell.
- Click a tag cell: opens a picker listing that column's choices.

Keyboard:
- Arrow keys: move the active cell.
- Shift with an arrow: extends the selected range.
- Ctrl or Cmd with an arrow: leaps to the edge of the grid in that direction.
- Tab and Shift+Tab: next or previous cell.
- Enter or F2: edits the active cell. Enter saves and drops down one row.
- Any printable character on an active cell: begins editing with that character.
- Escape: cancels an edit, or collapses a range to its anchor.
- Delete or Backspace: clears the selected cells.
- Ctrl or Cmd with C, X or V: copy, cut, paste. Copy writes tab-separated text with one line per row, which spreadsheet applications accept.
- Ctrl or Cmd with Z: undo. Adding Shift gives redo.
- Ctrl or Cmd with A: selects every cell.

## Motion (functional)
- A tag picker opens from its cell with a short drop-in.
- The sort indicator turns to the new direction.
- Checkboxes confirm briefly when toggled.
- With reduced motion requested, all of the above is removed.

## Accessibility
- The table is a grid. The active cell and the selected range are exposed so a screen reader tracks both.
- Column headers are buttons that report their sort direction.
- Each row checkbox is labelled with its row; the header checkbox reports the mixed state.
- Changes that are not evident from focus, such as the row count after a delete, are announced politely.

## Responsive
- On narrow screens the panel scrolls horizontally inside itself. Columns keep their minimum width.
- On touch screens, row checkboxes have at least a comfortable touch target.
- A visible edge signals that more content lies off to the side.

## Composition hints
Panel, icon, grid primitive with a cell focus model, sort button in the header, checkbox, chip, popover for choice picking, text input for cell editing, avatar or logo, toolbar with add-row, undo stack.

## Performance and limits
- Designed for up to a few hundred rows. Each edit is a single state update.
- The undo history keeps the most recent 100 steps.

## Acceptance checks
1. Dragging from A1 to C3 selects a 3x3 range; Shift with an arrow grows it by one row.
2. Pressing a printable key on an active cell starts editing with that key as the first character.
3. Enter in an edit commits it and moves the active cell down one row.
4. Copying a selected range and pasting into a plain text field yields tab-separated values, one line per row.
5. Pasting tab-separated text into an empty range fills cells beginning at the active cell.
6. Undo after a delete restores the cleared values; redo reapplies them.
7. Clicking a column header sorts ascending, then descending on the next click.
8. The header checkbox shows the mixed state when some, but not all, rows are checked.
9. With `read_only: true`, double-click does not start editing and Add row is absent, but copy still works.
10. `on_rows_change` fires once per edit, paste, clear, delete, undo and redo, with all rows.

## Amendment: structure and demo

Layout archetype: a card holding a title row, one grid, and a footer row. The grid is a flat table with a checkbox column at the leading edge and one column per data column. Nothing sits beside the grid; it fills the card width and scrolls inside itself on narrow widths.

Parts that must exist:
- Title row: heading at the leading edge with an optional icon.
- Header row: a select-all checkbox in the leading column, then one sortable header per data column, each with a direction indicator slot.
- Body rows: a row checkbox, then the cells. A title cell holds a logo followed by its text; a tag cell holds one chip; a link cell holds the target's host name; a text cell holds a plain value, including dates written as text.
- Footer row: an "Add row" control at the leading edge; at the trailing edge, a row count and a one-line editing hint.

Demo data for the gallery (our own names and values):
- Four data columns: title (with logo), tag (with fixed choices and tones), link, and text (renewal dates).
- Five rows of plausible tool or vendor records, each with a logo.
- Row count reads five; the editing hint reads that a double-click starts editing (our own wording).
- No checkbox ticked at rest; header checkbox unchecked.

States visible at rest in the gallery: title row, header row with four sort controls, five body rows, footer with Add row, count and hint. No range is selected, no editor is open, no sort indicator is set.

Acceptance checks:
11. The gallery demo shows the title row, the header row, five body rows and the footer row, stacked in that order inside one card.
12. The header row has a leading checkbox column followed by four sortable heads, in the order title, tag, link, text.
13. Title cells show a logo before the text; the tag cell shows one chip in its tone; the link cell shows a host name.
14. The footer holds Add row at the leading edge and, at the trailing edge, the row count and the editing hint.
15. At rest no range is selected, no editor is open and no sort indicator is shown.
16. With `read_only: true` (SSR test), the Add row control and the editing hint are absent and the checkbox column remains.

## Amendment 9: dark theme and narrow widths

Replaces: none.

At the 390px test viewport:
- The grid scrolls horizontally inside the panel. The page itself does not scroll sideways.
- The checkbox column and the title column stay pinned at the leading edge while the other columns scroll beneath them.
- Each column's minimum width is at least the drawn width of its widest content. For a tag column, that is the widest choice drawn as a chip, padding included. A chip is never partly outside its cell; a cell that cannot hold its chip widens instead.
- The sort control in each header keeps its full label, and its direction indicator stays in the same header cell.
- The footer's row count and editing hint move to a line beneath the Add row control and wrap inside the panel's gutters.

Acceptance checks, continued:
17. At 390px every tag chip lies fully inside its cell: each tag column's minimum width is at least the drawn width of its widest choice (SSR markup of the column min-width, plus a 390px screenshot with no chip partly outside its cell).
18. At 390px the grid scrolls sideways inside the panel while the checkbox and title columns stay pinned, and the page has no horizontal scroll (interaction test plus screenshot).
19. At 390px the footer's row count and editing hint sit on the line beneath Add row and do not share its line; at 1280px the footer stays on one line (SSR markup and both screenshots).
