# Policy Rule Table

Source item: affectUI Pro `components/decision-table` (functional reference only; see README).

## Purpose
A decision shown as a table of business rules. A request is checked row by row against the rules; the first (or every) rule that matches lights up and shows its outputs. Lets an agent that decides by policy (refunds, approvals, routing, pricing) show exactly which conditions were tested, against which values, and which rule produced the outcome. Makes a policy auditable: every condition is visible and every decision points at the rule that made it.

Not for a branching path taken step by step, a single decision a person must make, or routing between models.

## Data
| Field | Type | Meaning |
|---|---|---|
| `name` | string | Name of the decision, shown in the head. |
| `inputs` | InputColumn[] | Condition columns, left to right. |
| `outputs` | OutputColumn[] | Outcome columns, right of a quiet divider. |
| `rules` | Rule[] | One row per rule, in priority order. |
| `hit_policy` | `"U" \| "F" \| "P" \| "A" \| "C"` | Shown in the corner. Default `"F"`. |
| `request` | Request | The subject being decided. A new `id` starts a check. |
| `agent` | `{ id, name }` | The deciding agent. Its mark animates while a check runs. |
| `version` | string, optional | Small tag beside the name. |
| `history` | Request[] | Earlier requests shown as selectable faces in the foot. |
| `on_pick` | (request_id) => void | Fires when a history face is clicked, to check that request again. |
| `on_decide` | (rule_ids: string[]) => void | Fires once a check finishes, with the ids of the matching rules. |
| `pace` | number | Delay per rule while checking. Has a component default. |
| `class_name` | string, optional | Extra class on the root, for host-level theming. |

InputColumn: `{ id, label, type?, format?, width? }`. `format` turns the request's value into its chip text. `width` is the column's weight relative to others; default 1.

OutputColumn: `{ id, label, width? }`.

Rule: `{ id, when, then, note? }`.
- `when` maps input ids to conditions. A missing input id means "any".
- `then` maps output ids to either text or `{ text, tone?, logo? }`. `tone` is one of `ok`, `warn`, `bad`, `info` and renders the cell as a badge. `logo` is an optional mark.

Request: `{ id, name, photo?, source?, detail?, values }`, where `values` maps input ids to the request's value.

Conditions use decision-table notation: a dash for any, comparison operators such as `< 50`, ranges with inclusive or exclusive ends such as `[50..500]`, value lists such as `"Gold", "Platinum"`, and negation such as `not("Basic")`. The table evaluates them itself. A rule with empty `when` is a catch-all.

## Anatomy
In reading order:
1. Head: the decision name; a count of rules; the hit policy label. An optional version tag sits beside the name.
2. Request strip: the request's person (name, avatar or initials, source label, detail line), then one chip per input showing its formatted value.
3. Table: a header row with the hit policy corner cell, then one column header per input and per output, with an extra narrow divider between inputs and outputs. Input headers show the column label and its type.
4. Rule rows: each row has a rule number cell, one cell per input showing its condition, and one cell per output. Each input cell is marked as true, false or unknown for the current request once checked. A note column sits at the far right.
5. Foot: a live status line ("Checking rule n of N" or a settled result line), then a row of history faces, each a recent request with its own check action.

## States
- **Idle, not yet checked:** the table shows conditions and no marks; the status line reads a neutral ready line.
- **Checking:** the status line names the rule being checked. The current rule's input cells tick or cross one after another in column order, and the request chip for the value being tested is highlighted.
- **Rule failed:** the first input cell that is false stops evaluation of that rule. The rule's remaining cells are not evaluated and the row fades back to its resting appearance.
- **Rule matched:** every input cell of the rule is true. A light sweeps across the row and its output cells appear.
- **Unknown cell:** a condition cannot be evaluated against the request value (for example the value is missing). The cell reads unknown; the rule is not treated as matched.
- **Settled:** the status line states the outcome: which rule or rules matched. With hit policy First, checking stops at the first match and later rules are shown as not evaluated. With Unique, Any, Priority or Collect, every rule is checked and all matches are shown.
- **No rule matched:** the status line says so; a catch-all row is expected to prevent this, but the table does not invent an outcome.
- **Rule card open:** a card lists each condition next to the request's value and its result for that rule.
- **Focused rule:** the focused row carries a focus indicator for keyboard use only.
- **Reduced motion:** checking is instant; the settled result shows at once.
- **Empty rules:** the table shows its header and a single empty-state line; the request strip still renders.
- **Dark mode:** follows the dark theme of an ancestor, however the host signals it.

## Interactions
- **Pointer, rule row:** activates the rule card (rule number and its conditions).
- **Pointer, history face:** calls `on_pick` with that request's id, and the table checks it again from the first rule.
- **Pointer, request strip:** no action.
- **Keyboard, Tab:** one stop for the table's rules as a group, then each history face in order.
- **Keyboard, Arrow Up or Down:** moves focus to the previous or next rule.
- **Keyboard, Home or End:** moves focus to the first or last rule.
- **Keyboard, Enter or Space on a rule:** opens its rule card.
- **Keyboard, Escape:** closes the rule card and returns focus to the rule.
- A new request id starts a fresh check from rule 1. The same id does not re-check.
- `on_decide` fires once per finished check with the matching rule ids in table order.
- A check that is running when a new request arrives is cancelled and the new one starts.

## Motion (functional)
- Checking proceeds rule by rule; within a rule, input cells resolve left to right.
- A failed cell ends the rule's evaluation at once, then the row fades back.
- A matched rule shows a light sweep across its row, then its output cells appear.
- Pace is set by the `pace` value; changing it affects the next rule, not a rule in progress.
- The agent's mark animates only while a check is running.
- Reduced motion: the outcome appears without the sequence.

## Accessibility
- The rules form a table with column headers. Each rule row reads its number and whether it matched.
- Each checked cell reads as true, false or unknown; the text is always present, not colour alone.
- The rule card lists every condition with the request's value beside it.
- A polite live region announces which rule is being checked and which rule matched. Announcements do not repeat per cell.
- Focus rings appear only for keyboard focus.
- Status, tones and badges carry their words in the cell text, not only colour.

## Responsive
- At narrow widths the notes column leaves the table; each rule's card still shows its note.
- In narrow layouts the request chips wrap beneath the person.
- The table scrolls sideways inside its own frame; the page itself does not scroll sideways at phone width.
- Columns keep their relative weights as width changes.

## Composition hints
Table with sticky-style header, badge for tone and hit policy, chip for request values, avatar, popover or dialog for the rule card, live region, status line, history list, theme-aware tokens.

## Acceptance checks
1. With two inputs and a catch-all rule last, a request matching no specific rule settles on the catch-all rule and reports it.
2. With hit policy First, checking stops at the first matching rule; rules below it show no result.
3. With hit policy Any or Collect, every matching rule is reported and `on_decide` receives all matching ids.
4. A condition `> 500` evaluated against 120 shows false; the cell reads false and checking of that rule stops at that cell.
5. A range `[50..500]` includes both endpoints; a list `"Gold", "Platinum"` matches either value.
6. A missing input id in `when` matches any value.
7. A value that cannot be evaluated shows unknown and does not count as a match.
8. Enter on a rule opens its card listing every condition with the request's value; Escape closes it and returns focus to the rule.
9. Arrow keys move focus between rules; Home and End go to the first and last rule.
10. Clicking a history face runs the check again with that request; a request id already checked does not re-run.
11. With reduced motion requested, the settled result appears with no staged animation.
12. Below the narrow breakpoint, the notes column is hidden in the table and each rule's card still shows its note.
13. A table wider than its frame scrolls inside the frame; the page has no horizontal overflow at phone width.

## Amendment: structure and demo

**Archetype: rule table with a request strip above it and a history foot below.** The table is the dominant element; the request strip and foot frame it.

**Parts that must exist**
- Head: decision name, rule count, hit policy label.
- Request strip: the request's person line, then one chip per input.
- Rule table: header row, rule rows with condition, outcome and note cells, a divider between inputs and outputs.
- Foot: live status line and history faces.

**Demo data (ours)**
- Decision name: "Refund approval". Seven rules. Hit policy First.
- Inputs: Amount (number), Tier (text), Reason (text), Days (number).
- Outputs: Decision, Next step, Note.
- Rules, in order:
  1. Amount greater than 500: Decision "Review", next step "#refunds", note "Large refunds need a manager".
  2. Amount at most 50 and Days at most 30: Decision "Approve", next step "Refund", note "Small and recent".
  3. Amount in the range 50 to 500 inclusive and Tier "Gold" or "Platinum": Decision "Approve", next step "Refund", note "Loyal customers". Days at most 60.
  4. Reason "Damaged" or "Lost" and Days at most 30: Decision "Approve", next step "Refund", note "Ask for a photo if damaged".
  5. Reason "Changed mind" and Days greater than 14: Decision "Reject", next step "Reply", note "Outside the 14-day window".
  6. Days greater than 60: Decision "Reject", next step "Reply", note "Too late for a refund".
  7. Catch-all (no conditions): Decision "Review", next step "Ticket", note "Anything else".
- Request shown: "Sofia Marín", source "Intercom", detail "Order #4655", Amount $120, Tier Basic, Reason "Changed mind", Days 20.
- History: four other recent requests as faces, each checkable again.

**Visible at rest**
- Head reads "Refund approval", 7 rules, hit policy First.
- Request strip shows the chips for Amount, Tier, Reason and Days.
- Table shows all seven rules with conditions and outcome columns; the note column is visible at desktop width.
- Status line shows a settled result for the current request.
- History faces below the table.

**Acceptance checks (continued)**
14. At desktop width the head, request strip, table and foot appear in that order from top to bottom.
15. The demo table shows seven rules; rule 7 has no conditions and reads as the catch-all.
16. The demo's current request, with Amount 120, Tier Basic, Reason "Changed mind" and Days 20, settles on rule 5 under hit policy First, and the status line names rule 5.
17. Rules 1 to 4 show no match and rules after the matching rule are not reported as matched.
18. Hit policy label reads "First" in the head corner, and the head also carries the rule count.
19. Clicking a history face re-runs the check with that request and the status line changes accordingly.
