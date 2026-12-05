# Grounded Field Extraction Map

Source item: affectUI Pro `components/source-map` (functional reference only; see README).

## Purpose
Shows what a model pulled out of a source document (an email, a chat message, a contract) as a list of typed fields, and links every extracted value back to the words in the source it came from. A field the text does not support is shown as absent rather than filled with a guess. Used where people must trust extraction: invoices, orders, contracts, support tickets.

## Data
| Field | Type | Meaning |
|---|---|---|
| `documents` | Document[] | Source documents shown one after another. |
| `model` | `{ id, name, subtitle? }` | The reader. `id` selects its small mark; `name` and `subtitle` are shown in the extractor header. |
| `auto_play` | boolean | Fills fields and advances to the next document by itself. Default true. |
| `class_name` | string, optional | Extra class on the root. |

Document:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Identity. |
| `title` | string | Shown in the document card header, e.g. the subject line or ticket id. |
| `text` | string | The full source text. Rendered verbatim, with no markup. |
| `source` | `{ kind, label }`, optional | Where the document came from (for example an inbox or a chat tool). `kind` selects a small mark; `label` is the name shown. |
| `meta` | string, optional | Muted line under the title, such as sender and time. |
| `fields` | Field[] | Values to extract, in display order. |

Field:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Identity. |
| `label` | string | Key shown on the field row, e.g. `due_date`. |
| `type` | string | Declared type shown beside the label (`string`, `number`, `date`, `enum`, `boolean`, `email`, and similar). Each type gets a distinct colour pairing with its words in the source. |
| `value` | string, optional | The extracted value, displayed as given. Omit when the text does not hold a value. |
| `quote` | string, optional | The exact substring of `text` the value came from. Used to find the words to highlight and to draw the link. If absent, or not found in `text`, the field shows as not in input. |

Behavioural rule the implementer must honour: the component locates `quote` by exact substring match in `text`. A field whose quote is missing or unmatched is treated as "not in input", even if `value` is set. Fields with no `value` and no `quote` are also "not in input".

## Anatomy
Two columns inside a card, read left to right:

1. **Document card (leading column).** Header row: source mark and source label at the leading edge; a small status badge at the trailing edge reading the document's progress. Below: title, muted meta line, then the document text. Words covered by a quote are marked in the field's type colour.
2. **Extractor card (trailing column).** Header row: model mark, model name and subtitle at the leading edge; a count badge at the trailing edge, such as "5/6 from input", that updates as fields fill. Below: the field rows, one per field, each showing type-coloured label and type word at the leading side and the value (or the not-in-input marker) at the trailing side.
3. **Connectors.** A curved line runs from each quoted span in the document text to its field row across the gap between the columns. Lines exist only for fields with a matched quote.
4. **Document stack.** When more than one document is given, the next document is stacked above the previous one, and the sequence is visible as a progress indicator (one mark per document) in the card header.
5. **Playback control.** Pause/resume control in the surface's header area, plus previous and next controls, shown when more than one document is given.

## States
- **Idle / reading:** document card shows its text with no highlights; extractor card shows field rows with a placeholder value and a "reading" status badge.
- **Filling:** fields fill one at a time in display order. On fill the word span in the document gains the field's type colour, the connector draws, and the value appears.
- **Found:** value displayed; quote highlighted; connector present; count badge incremented.
- **Not in input:** no connector, no highlight; the trailing side shows a muted "Not in input" marker in place of the value. The field row remains and counts toward the total but not toward "from input".
- **Document complete:** status badge reads the completed count; the card is announced once.
- **Document transition:** the finished document blurs and recedes; the next document blurs in above it.
- **Paused:** the sequence stops at the current field; playback controls show paused.
- **Focused field:** its row shows a focus state; its quoted words and its connector are emphasised; other rows and document text fade back.
- **Focused document region:** when a long text is focused for reading, its scroll area is the focus target.
- **Reduced motion:** every field shows at once in its final state (found or not in input); no transitions.
- **No documents:** empty surface with no document card; extractor card shows the model header only.
- **Document with zero fields:** document card renders its text; extractor card shows an empty list with count "0/0 from input".

## Interactions
- **Pointer, hover or press on a field row:** focuses that field, emphasising its quote span and connector and fading the rest. The sequence is held while the pointer is on the row; releasing resumes the schedule before the next document.
- **Pointer, hover on a quoted span in the document:** focuses the matching field.
- **Pointer, play/pause control:** toggles playback.
- **Pointer, previous/next control:** shown when paused; moves between documents.
- **Keyboard, Tab:** visits the playback controls, then each field row (in display order), with the long document text reachable as its own scroll region between document header and the field list.
- **Keyboard, focus on a field row:** same effect as pointer focus.
- **Keyboard, Space or Enter on a field row:** no action beyond focus; the row is a named control for inspection, not a form input.
- **Keyboard, Left/Right arrows on the playback group:** previous and next document, when paused. Space on the playback control toggles pause.
- Playback never changes data; all interaction is read-only.

## Motion (functional)
- Fill sequence: a field's words take its type colour, then a line draws from the words to the field, then the value blurs in. Fields fill in display order, one after another.
- Focus: pointing at a field fades other rows and other document text; the emphasised connector stays solid.
- Document change: next document blurs in over the previous one; the model mark gives a brief activity pulse while a document is being read.
- Reduced motion: all fields at final state immediately; no line draw, no blur, no pulse.

## Accessibility
- Each field row is a button named by its key and value, e.g. "due_date: 2026-12-15"; a field with no value is named "not in input".
- Focusing a field highlights its quoted words and connector, and scrolls a long document so the quote is visible.
- Long document text is a scrollable region reachable with Tab.
- Pause stops the sequence. While paused, previous and next step through documents.
- When a document is complete it is announced once, e.g. "Invoice INV-20418: 5 of 6 fields found in the input". Mid-fill values are not announced one by one.
- Colour is never the only carrier of meaning: found and not-in-input states are also expressed as words in the name and visible text.
- Focus ring shown for keyboard focus only.

## Responsive
- Fills the width of its container.
- At phone width the two columns stack: document card above extractor card. Connectors are hidden in the stacked layout; the type colours still pair words with fields.
- In narrow cards, type words are dropped to keep the value readable.
- Long labels, keys and values truncate with an ellipsis; the full text is shown on hover.
- A long document scrolls within its card, with a fade at the bottom edge while more text remains.
- Dark mode follows the app's theme setting, inherited from the page root.

## Composition hints
Card for each column; header row with mark, label and badge; count badge; a scrollable text region with highlight spans; keyed list rows with trailing value; a link layer drawn from span positions to row positions; playback control group; status badge; mark components for model and source kinds; a text measurement utility for matching quotes.

## Acceptance checks
1. A field whose `quote` is an exact substring of `text` receives a highlighted span and a connector to its row once filled.
2. A field whose `quote` is absent from `text`, or has no `quote`, shows "Not in input" and has no highlight or connector, even when `value` is set.
3. A field with `value` and no `quote` is shown as not in input; the value is never displayed.
4. The count badge reads "N/M from input", where N counts fields with a matched quote and M counts all fields in the document.
5. With `auto_play` true and two documents, fields of the first document fill in display order, then the second document appears and fills in the same way.
6. Hovering a field row fades the other rows and text, and emphasises its quoted span and connector; moving away restores them.
7. Pausing stops the fill sequence; Previous and Next then step through documents; pressing play resumes.
8. Each field row is reachable with Tab and is named "key: value", or "not in input" when absent.
9. With reduced motion requested, all fields display their final state at once and no transitions run.
10. At phone width there is no horizontal page scroll; the two columns stack and no connector is drawn.
11. Long values truncate with an ellipsis and show in full on hover.
12. Quotes are matched on the text as given; a quote differing only in case or whitespace from the text is treated as absent.

## Amendment: structure and demo

**Archetype: source-to-extraction split view.** A document card sits on the leading side; an extractor card sits on the trailing side; curved connectors cross the gap from quoted words to field rows.

**Parts that must exist**
- Document card with source mark, source label, status badge, title, meta line and highlighted text.
- Extractor card with model mark, model name, subtitle, count badge and field rows.
- Connector layer with one curve per matched field.
- Playback controls.

**Gallery demo (our own content, two documents):**
- Document 1: source "Inbox", title "Invoice INV-20418: November retainer", meta line "billing@northwind.example · Nov 30". Text includes the invoice number, the vendor name, a total amount, a due date and a bank account reference. Fields: `vendor` (string, matched), `invoice_no` (string, matched), `amount` (number, matched), `due_date` (date, matched), `account_last4` (string, matched), `po_number` (string, no quote, shown as not in input). Count badge reads "5/6 from input" once settled.
- Document 2: source "Chat", title "Order help", meta line "Customer · 2 min ago". Text is a short customer message including an order id, a product name, a complaint word, a refund request and a contact email. Fields: `order_id` (string, matched), `product` (string, matched), `issue` (enum, matched), `wants_refund` (boolean, matched), `email` (email, matched), `order_total` (number, no quote, not in input). Count badge reads "5/6 from input".
- Model: name "Field extractor", subtitle "Typed output".

**Visible at rest in the gallery:** the first document card with its text, a status badge reading reading or done; the extractor card with its header and count badge; field rows with values filled and one row showing "Not in input". The playback control group visible. Connectors drawn for filled fields when the sequence has finished.

**Acceptance checks (continued)**
13. The gallery shows two document cards in sequence and an extractor card with six field rows for each document.
14. The "Not in input" row on each document has no connector and no highlight in its text.
15. Hovering `issue` in document 2 highlights the quoted words in that document and draws only that field's connector emphasised.
16. At desktop width the document card is on the leading side and the extractor card on the trailing side of the same row.
