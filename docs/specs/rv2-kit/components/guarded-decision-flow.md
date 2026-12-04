# Guarded Decision Flow
Source item: affectUI Pro `components/decision-loop` (functional reference only; see README).

## Purpose
Shows, one event at a time, how a model's decision becomes an action. The reader sees the incoming event, the model's typed choice with a score for every option it weighed, a fixed list of plain-code rules evaluated in order, and then either the action the decision reached or a person who is asked to look. Each event's outcome is recorded so the reader can see where decisions went and how often the automatic path was taken.

Use it to explain human-in-the-loop behaviour: what runs without a person, what a person sees first, and how moving a confidence threshold changes that line.

Not for: sending work to the agents that perform it (use a routing map), deciding by a fixed table with no model (use a decision table), or a person approving what an agent wants to do before it runs (use an approval gate).

## Data
| Field | Type | Meaning |
|---|---|---|
| `events` | LoopEvent[] | Inputs taken one after another. Each has `id`, `title`, optional `text`, optional `source`, optional `fields` (label/value pairs shown as chips), `decision` and optional `outcome`. |
| `decision` | `{ choice, scores }` | `choice` names one of the actions or `"review"`. `scores` maps every option the model weighed to a number between 0 and 1. The chosen option must be the highest score. |
| `outcome` | string, optional | Where the decision ultimately landed once known. Only set after the fact; it feeds the model's hit rate, not the live animation. |
| `actions` | LoopAction[] | Destinations a decision can reach when every rule holds. Each has `id`, `label`, optional `via` (the system it goes to), optional `logo`, optional `count` (how many items already went there). |
| `rules` | LoopRule[] | Plain-code guards applied after the threshold, in order. Each has `id`, `code` (the rule as written), optional `why`, and `test` (a predicate over the event's fields and the decision). `test` is the source of truth. |
| `model` | `{ id, name, subtitle?, details? }` | The model card. `id` selects the card's mark. `details` is a list of `{ label, value, icon? }` shown in its info card. |
| `review` | `{ label, via?, count? }` | Destination taken when any rule fails. Defaults to a human review queue labelled "Human review". |
| `threshold` / `defaultThreshold` | number | Confidence the model must reach to act alone. Range 0.50 to 0.95, default 0.85. `threshold` is controlled; `defaultThreshold` is used when the component manages its own value. |
| `onThresholdChange` | (t: number) => void | Fires when the threshold is moved by its controls. |
| `autoPlay` | boolean | Advances to the next event by itself. Default on. |
| `onRoute` | (event, to: string) => void | Fires when a decision reaches an action, with the action's `id` or `"review"`. |
| `className` | string, optional | Extra class on the root. |

Derived, not supplied: the chosen option's score is the one shown beside its destination; the event announcement text is built from title, chosen option and its score.

## Anatomy
The flow reads left to right as one row of four stations, joined by connectors. Below the wide breakpoint (see Responsive) the stations stack vertically in the same order.

1. **Input card.** Header line with the event's source name and the event's title. Body text of the event. A row of field chips (label and value). A pager at the foot: previous, a counter such as "3 / 6", and next, with a pause control beside them.
2. **Model card.** Header with the model's name and optional subtitle, then a typed-output section. The output shows the chosen option (or a "deciding" word while the model is working) and a list of score bars, one per option the model weighed. Each bar is labelled with the option's name and carries its numeric score. A small info control opens the model's details card.
3. **Rules card.** Two parts:
   - A threshold row: a label "sure enough to act alone", the current threshold as a number with decrement and increment controls, and the group of acts-alone range for the current threshold.
   - One line per rule: a leading condition word, the rule's clause as a short reading of `code` with each operand shown beside its status word, and the rule's plain-language `why` when present. The final line is the consequence: "then" the action, "else" the review destination.
4. **Actions card.** One row per action plus one row for the review destination. Each row shows the label, the `via` system name, and a count. The row that the current decision reached carries the "last decision" marker.

Connectors: input to model, model to rules, rules to each action row. A connector carries a light only while an event is travelling along it.

Info cards: opened from the model card and from each action row. A small card with the detail list, or with the `via` and `count` details.

## States
- **Idle at start:** the first event is shown in its input state with no decision yet; the model shows a deciding word and no bars filled; the rules show their conditions as waiting; no action row is marked.
- **Deciding:** the model's score bars grow from zero toward their values. The chosen option's label reads its name once the decision arrives.
- **Evaluating rules:** rules settle in order. Each rule is either holding (the condition passes), failing (the condition does not pass), or not yet checked. A rule after a failing rule is not checked, because the first failing rule sends the event to review.
- **Routed to action:** the chosen action row is marked as the last decision and its count increases by one. Every rule holds.
- **Routed to review:** at least one rule fails. The review row is marked and its count increases by one.
- **Paused:** automatic advance stops. The pager remains active.
- **Paused and stepping:** previous and next move through events one at a time, each shown already decided.
- **Threshold changed:** the acts-alone condition is re-evaluated for the current event. An event that was routed to an action may become a review if the threshold is raised above its score, and the reverse when it is lowered. The decision is recomputed; the model's scores do not change.
- **Last event reached:** with autoplay on, the sequence returns to the first event. With autoplay off, the pager stays on the last event.
- **Single event:** the pager is hidden, and the flow shows that event only.
- **Empty `events`:** the input card reads a neutral empty message; the model, rules and actions show their structure with no decision and zero counts.
- **Long text:** titles and names truncate with an ellipsis and show in full on hover or focus. Rule clauses shorten their condition wording before their operand values do.
- **Counts:** numbers read with grouping; above a few thousand they abbreviate with one decimal place and a unit letter.

## Interactions
- **Pointer, pager:** previous and next step through events; activating either one pauses automatic advance.
- **Pointer, pause control:** toggles automatic advance.
- **Pointer, threshold controls:** each step moves the threshold by a fixed increment, clamped to 0.50 and 0.95, and calls `onThresholdChange`.
- **Pointer, model or action row:** opens its info card; a click outside closes it.
- **Keyboard, Tab:** focuses in reading order: pager controls, pause control, the model's details control, the threshold controls, then each action row's details control.
- **Keyboard, Enter or Space on a pager control:** acts as a click.
- **Keyboard, Enter on a model or action row:** opens its info card with focus moved to the first item in it.
- **Keyboard, Esc:** closes an open info card and returns focus to the control that opened it.
- **Keyboard, arrow keys on the threshold controls:** Up raises and Down lowers the threshold by one increment, in the same way as the visible controls.
- Activating the threshold controls does not change the pager position and does not pause automatic advance.

## Motion (functional)
- Each event enters: its input card's body transitions out and the next event's body transitions in while a brief highlight passes through the model card.
- While the model is deciding, its score bars grow from zero to their values.
- A light travels along each connector in sequence as the event moves through the stages.
- Rules settle one after another, in order, each ticking or crossing once its condition is known.
- The chosen action's count rises by one when the decision arrives.
- Reduced motion: all of the above is off. Bars show their values, rules show their final state, and counts update without animation. The flow is still, and the pager still works.
- Changing the threshold re-runs the rules settle step only, without the model's deciding animation.

## Accessibility
- The whole flow is a labelled region. Each station is a labelled group: input, model, rules, actions.
- Once an event has been routed, one polite announcement is made in the form "<event title>: <chosen option> at <score> → <destination>". Intermediate states are not announced.
- Each rule states in words whether it holds, fails or was not checked. The status is never conveyed by colour or glyph alone.
- Score bars expose their option name and numeric score as text.
- The threshold is exposed as a numeric value with the two controls named "Lower the threshold" and "Raise the threshold". Activating a control keeps focus on that control, at either end of the range.
- The pager exposes the current position as "n of m" and the controls as "Previous event" and "Next event".
- Info cards are dialogs with focus management as in the Interactions section.
- A focus ring is shown only for keyboard focus.
- Paused state is announced as the pause control's state.

## Responsive
- Fills its container's width.
- Wide breakpoint: the narrowest container width at which the four stations still fit in one row with their titles readable.
- At or above the wide breakpoint: four stations in one row, with connectors between them.
- Below the wide breakpoint: stations stack vertically in the order input, model, rules, actions; connectors step aside and each station keeps its own full width.
- Long titles, names and rule clauses truncate with an ellipsis and reveal the full text on hover or focus.
- Counts and scores never wrap mid-number.
- The flow never scrolls horizontally on a phone-width page.
- Theme-aware: follows the host's light or dark setting when the host marks dark mode on an ancestor (usually the document root). Light and dark are both complete.

## Composition hints
Card, pager with buttons, icon button, switch or pause toggle, stepper control for a numeric value, score bar, rule line with status glyph and word, dialog or popover, live region for announcements, a number formatter for counts and scores.

## Acceptance checks
1. With `threshold` at 0.85 and a decision whose chosen option scores 0.94, with all rules holding, the event routes to the chosen action and `onRoute` receives that action's `id`.
2. Lowering `threshold` below an event's chosen score leaves its routing unchanged; raising it above that score routes the same event to `"review"`.
3. When any rule fails, the event routes to `"review"`, every rule after the first failing rule shows as not checked, and `onRoute` receives `"review"`.
4. Stepping with the pager moves to the next event and pauses automatic advance; the counter reads "n of m".
5. Pressing Enter on the threshold's decrement control lowers the threshold by one increment and calls `onThresholdChange` with the new value; the value never goes below 0.50 or above 0.95.
6. Tab order matches the reading order in Anatomy; focus never enters an info card's content until it is opened.
7. Esc closes an open info card and returns focus to the control that opened it.
8. An announcement is made once per routed event, containing the title, the chosen option, its score and the destination.
9. With reduced motion requested, no animation runs; the final bars, rule states and counts are visible at once.
10. Below the wide breakpoint, at phone width, the four stations stack in the stated order and the page never scrolls horizontally.
11. Every score bar's text reads its option name and score.
12. A decision whose `choice` names an option not present in `scores`, or whose chosen option is not the highest score, is rejected at input with a clear error rather than rendered.

## Amendment: structure and demo

Layout archetype: a single panel holding the four stations in one row at wide width, with the pager and pause control under the input station. This amendment replaces nothing in the sections above; it fixes the gallery demo.

Gallery demo (our own data and names):
- Domain: invoice dispute handling for a billing product.
- Events: six disputes, the first titled "Duplicate charge on my subscription", source name "Support inbox", with two field chips "Amount: 49" and "Plan: Team", and text describing a request to reverse a duplicate charge.
- Model card: name "Triage model", subtitle "Model B", details with one row "Version" and one row "Calibration window".
- Options weighed for the first event: "Credit refund" (chosen, 0.94), "Send help article" (0.11), "Bug report" (0.07). Scores are shown as two-decimal numbers.
- Threshold: 0.85 (default). The threshold controls are visible with the lower and raise controls enabled.
- Rules, in order: (1) the chosen option's score is at or above the threshold; (2) the amount is at or below 50; (3) the number of refunds already issued on the account is below 2. The consequence line reads "then Credit account" and "else Ask a person".
- Actions: "Credit account" (via "Billing ledger", count 41), "Send help article" (via "Help centre", count 128), "Open bug report" (via "Issue tracker", count 17). Review destination "Finance review" (via "Support team", count 23).
- Gallery state at rest: first event shown and routed to "Credit account" with all three rules holding; the "Credit account" row marked as last decision; pager reads "1 / 6"; automatic advance on; no info card open.

Visible at rest in the gallery: the four stations; the pager with "1 / 6"; the threshold at 0.85 with both controls; three rules holding; the last-decision marker on one action row; no review row marked; no info card open.

Additional acceptance checks:
13. The gallery shows four stations in one row at wide width; the pager sits under the input station.
14. The model's score bars show three options, with "Credit refund" the highest at 0.94.
15. All three rules show as holding at rest; the consequence line reads "then" the action and "else" the review.
16. The "Credit account" row carries the last-decision marker; its count reads one higher than its resting value of 41 once the decision has arrived.
17. Clicking "Next event" on the gallery moves to event 2 and the counter reads "2 of 6"; automatic advance is paused.
