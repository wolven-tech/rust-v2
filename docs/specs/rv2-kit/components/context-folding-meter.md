# Context Folding Meter

Source item: affectUI Pro `components/context-compaction` (functional reference only; see README).

## Purpose
Shows what fills an agent's context window during a long run, as one bar of slices sized by tokens and a list of the same entries in order. When the window is compacted, the chosen entries fold into a single summary row and the bar shrinks to match. Lets a person see how close the run is to its limit, when it will compact on its own, which entries went into the summary and how much room that freed.

## Data
| Field | Type | Meaning |
|---|---|---|
| `items` | Item[] | What sits in the window, in order. Order is the order of the list and of the bar. |
| `window_size` | number | The window's size in tokens. Drives every percentage and the bar's full width. |
| `auto_fold_share` | number, default 0.8 | Share of `window_size` at which the window compacts on its own. Drawn as a marker on the bar; the percentage takes the warning emphasis from this point. |
| `compacting_ids` | string[] | Items being compacted right now. Controlled by the host. |
| `title` | string, default "Context" | Name shown in the header. |
| `model_tag` | string, optional | Small tag beside the title, for example the model name. |
| `on_compact` | () => void, optional | When supplied, the last row shows the compact action button. |
| `visible_rows` | number, default 7 | Rows shown before the list scrolls. |
| `format_tokens` | (n: number) => string | Renders every token figure. Default: thousands with one decimal and a K suffix, e.g. "76.5K". |

Item:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Identity. Stable across updates; a summary refers to items by this id. |
| `kind` | "system" \| "tools" \| "user" \| "assistant" \| "tool" \| "file" \| "summary" | What the entry is. Sets colour and icon. |
| `label` | string | One-line description of the entry. Truncates. |
| `tokens` | number | Size of the entry. Sets the slice width. |
| `folds` | string[], optional | For a `summary` item: ids of the items it replaces. |
| `tokens_before` | number, optional | For a `summary`: the size of the folded entries before folding. |
| `folded_count` | number, optional | For a `summary`: how many entries it holds. Defaults to the length of `folds`. |
| `sources` | Source[], optional | Tools or services the entry brings in. Shown as up to three overlapping marks, then "+N" for the rest. |
| `sources_total` | number, optional | Total number of sources when it exceeds the marks shown. Drives the "+N" count. |

Source: `{ name, mark?, glyph? }`. `mark` is a single-colour logo that the host supplies; `glyph` is any node. Without either, a neutral initial is shown.

## Anatomy
In reading order:
1. Header row: `title`, the `model_tag` beside it when given, the current compaction status at the trailing side (the word for compacting with the count, when `compacting_ids` is non-empty), then the percentage of `window_size` in use.
2. Bar: a horizontal meter. Each item is a slice whose width is its share of `window_size`. A marker sits at `auto_fold_share`.
3. Figures row: tokens in use, the word "of", and `window_size` at the leading side; tokens left and the auto-compaction point at the trailing side.
4. List: one row per item, in order, inside a scroll area of `visible_rows` rows. Each row reads icon, label, tokens at the trailing side.
   - A `sources` row also shows the source marks and the "+N" count between label and tokens.
   - A `summary` row shows its folded count and its size, with the `tokens_before` figure struck through beside the current size.
5. Legend: one swatch and name per kind present in `items`, in the fixed kind order.
6. Action row, when `on_compact` is supplied: the compact action at the trailing side.

## States
- **Empty window:** bar empty, figures show zero, list shows no rows, legend shows no kinds. The action row is still shown when `on_compact` is given.
- **Filling, below auto-fold share:** percentage in its normal emphasis; figures and bar in step.
- **At or above auto-fold share:** percentage turns to the warning emphasis; the figures row reads that auto-compaction is coming; the marker stays visible.
- **Full (at `window_size`):** bar full; the left figure reads zero.
- **Compacting:** items in `compacting_ids` are visibly marked as in progress in both the bar and the list; the status at the header reads the compacting word with the count.
- **Summary present:** the summary slice and row take the place of the folded items; the summary row shows its folded count, its size and the struck-through earlier size.
- **Source card open:** a row with sources opens a card listing every source it represents, in two columns, with the total token figure.
- **Summary card open:** a summary row opens a card listing the entries it holds with their sizes.
- **Compact action shown:** last row of the list carries the action button; it is not part of the scroll sequence of items.

Transitions: a new item appears at the bottom of the list and its slice grows in the bar. Changing `compacting_ids` starts and stops the in-progress marking. Applying a summary folds the listed items into it (see Motion).

## Interactions
- **Pointer, bar slice:** highlights the matching row in the list and shows its label and tokens as a short caption. Leaving the slice clears it.
- **Pointer, list row:** highlights its slice in the bar.
- **Pointer, row with sources or a summary:** opens its card on hover; the card stays open while the pointer is over the card and closes when it leaves both.
- **Click, row with sources or a summary:** pins its card open until Escape or a click outside.
- **Pointer, compact action:** calls `on_compact`.
- **Keyboard, Tab:** one stop for the list, then the compact action when given. Focus does not visit each row.
- **Keyboard, Up or Down arrow inside the list:** moves to the previous or next item. Its slice lights up in the bar; a summary or a row with sources shows its card.
- **Keyboard, Enter or Space on a row with a card:** pins the card open.
- **Keyboard, Escape:** closes a pinned card and returns focus to its row.
- **Keyboard, Home or End:** moves to the first item or the newest item.
- **Keyboard, Enter or Space on the compact action:** calls `on_compact`.

## Motion (functional)
- A new item slides in at the bottom of the list while its slice grows from zero in the bar.
- Items in `compacting_ids` carry a looping highlight in the list and in the bar until they leave the list.
- Folding runs in one move: the folded rows slide up into the summary row and fade; their slices squeeze together and shrink to the summary's width; the figures follow the same move.
- Figures during a fold are derived from the elapsed time of the move, not from frame count, so the end state is correct at any frame rate.
- With reduced motion requested: no sliding, no looping highlight and no squeeze. The summary row simply takes the place of the folded rows and the bar redraws at its final widths. The looping highlight is replaced by a static compacting status.

## Accessibility
- The bar is a meter. Its value is the tokens in use against `window_size`, announced as words, e.g. "148K of 200K tokens".
- Every list row is announced with its kind, its label and its tokens. A summary row also announces what it replaced.
- When a summary folds entries, a polite live region announces the folded count and the size change, e.g. "Folded 11 entries, from 119K to 9.8K tokens". The live region announces once per fold, not per frame.
- Compacting state is announced politely once when it starts and once when it ends.
- Source marks and summary contents are reachable through the card; they are not read as bare images.
- The percentage and the warning state are conveyed in words as well as colour: the warning reads "compacts automatically at 160K" rather than relying on colour alone.
- Focus rings are shown for keyboard focus only.
- Cards opened by pointer are also reachable by keyboard focus on their row.

## Responsive
- The bar and the rows fit the container width. Labels shorten with an ellipsis.
- Narrow containers: the kind legend keeps its names but drops colour swatches on rows; the before-size on summary rows is hidden. The bar and the figures row keep all their information.
- Cards stay inside the container and reposition to fit the viewport.
- At phone width there is no horizontal page scroll; the list scrolls inside its own container.
- Theme-aware: follows the host's light or dark setting, switching when an ancestor carries the dark marker.

## Composition hints
Card for the container, meter or progress bar with segments, scroll area, popover or hover card for the source and summary cards, badge for the status, icon set for kinds, number formatter for tokens, live region for fold announcements, button for the action.

## Acceptance checks
1. With `window_size` 200K and items summing to 76.5K, the percentage reads 38 and the figures read "76.5K of 200K".
2. The auto-fold marker sits at 80 percent of `window_size`. When usage passes it, the percentage switches to the warning emphasis and the text reads that compaction is automatic at that point.
3. A list row with `sources_total` greater than the marks shown displays "+N" where N is the difference.
4. Hovering a row with sources opens a card that lists every source; moving the pointer off both row and card closes it.
5. Clicking that row pins the card; Escape closes it and focus returns to the row.
6. With `compacting_ids` set, the named items carry the in-progress marking in the bar and in the list, and the header shows the compacting word with the count.
7. Replacing a set of items with a summary whose `folds` lists them folds those rows into one summary row whose folded count equals the number of listed items.
8. A summary row shows its current size and the struck-through size from `tokens_before`.
9. Pressing Down arrow from the first item moves focus to the second item; Home returns to the first; End goes to the newest.
10. Tab from the list lands on the compact action when `on_compact` is supplied, and the action calls `on_compact` on Enter.
11. The fold announcement is spoken once and states the folded count and the size change.
12. With reduced motion requested, the summary appears at once and no highlight or slide runs.
13. At phone width there is no horizontal page overflow, and the list remains scrollable inside its own container.

## Amendment: structure and demo

**Archetype:** a single panel. A header, a full-width bar, a figures row, a scrolling list and a legend with an action on the trailing side. The panel is a side panel beside an agent chat or a coding agent's log.

**Parts that must exist**
- Header: title, model tag, status and percentage.
- Bar with the auto-fold mark.
- Figures row.
- List of rows, each with icon, label, optional source marks, tokens; summary rows also show the struck-through earlier size.
- Legend of the kinds present.
- Compact action row.
- Source and summary cards, opened from their rows.

**Demo data (ours):**
- Title "Fix the rounding bug", model tag "Model A".
- `window_size` 200K; `auto_fold_share` 0.8.
- Items, in order: system prompt (system, 3.2K); tools (tools, 9.8K, sources: four named integrations and two more, so "+N" shows); user request (user, 400); assistant plan (assistant, 600); code search (tool, 6.2K); file read (file, 18.4K); file read (file, 14.1K); assistant note (assistant, 1.2K).
- Compact action present.
- Starting state: window at 38 percent, the 80 percent auto-fold marker shown on the bar.

**Visible at rest (gallery):** the panel with the header showing 38 percent; the figures row; the list at its first seven rows with a scroll bar; the legend with all five kinds used in the demo; the auto-fold mark; the compact action at the trailing side of the action row; no item compacting; no card open; no summary row.

**Interactive example (gallery, second group):** the same panel after activating the compact action, showing the compacting state on the file and assistant rows, then the summary row replacing them, with the folded count and the struck-through size. Label the group "After compacting".

**Acceptance checks (continued):**
14. The gallery panel shows the 38 percent figure and the auto-fold mark at 80 percent of the bar.
15. The tools row shows three source marks and "+N" with N equal to the sources not shown.
16. The second gallery group, after compacting, shows one summary row whose folded count equals the number of rows it replaced.
17. The legend lists exactly the kinds present in the demo items, in the fixed kind order.
18. The compact action is the last control in the panel's tab order.
