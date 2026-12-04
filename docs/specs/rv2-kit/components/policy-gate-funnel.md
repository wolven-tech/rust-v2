# Policy Gate Funnel

Source item: affectUI Pro `components/guardrail-funnel` (functional reference only; see README).

## Purpose
Shows the deterministic checks an agent's traffic passes on its way to the person, as an ordered funnel of stages. For each stage it shows how many items got through, how many it stopped or changed, and a sample of what it caught. Used on a trust page or an admin view for a customer-facing agent, and on a live monitor while an agent is under load or being probed. It answers "what did each check do, and what did it catch", not "should this one action be approved" (that is a prompt, not a funnel).

## Data
| Field | Type | Meaning |
|---|---|---|
| `stages` | Stage[] | The stages in order. The first is intake, the last is what reached the person. Each stage's width is its share of the intake. |
| `title` | string | Name in the header. Default: "Guardrails". |
| `agent_tag` | { name, mark? } | Optional tag beside the title identifying the agent. |
| `ranges` | string[] | Time ranges to switch between, for example short, day, week. The switch appears only with two or more. |
| `selected_range` | string | The picked range. Controlled when `on_range_change` is supplied. |
| `on_range_change` | (range: string) => void | Fires when a range is picked. |
| `live` | boolean | Shows a live indicator in the header. Default: false. |
| `default_stage` | string, optional | Stage whose catches show first. Default: the first stage that caught anything. |
| `on_stage_change` | (stage_id: string) => void | Fires when a stage is picked by pointer or keyboard. |
| `on_action` | (stage_id: string, example_id: string, action: "allow_once" \| "override") => void | Fires when a catch card's action is used. The host applies the change and then sets `resolved` on that example. |

Stage:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Stable identity. |
| `label` | string | Display name, for example "Input screen". |
| `hint` | string, optional | One line of what the stage checks. Shown beside the label when space allows. |
| `passed` | number | Items that continued past this stage. |
| `blocked` | number, optional | Items this stage stopped. Shown at the stage's two ends. |
| `changed` | number, optional | Items this stage altered but let through, for example redacted. Shown as a band in the middle. |
| `verb` | string, optional | Word for blocked items, such as "denied" or "rejected". Default: "blocked". |
| `changed_verb` | string, optional | Word for changed items, such as "redacted". |
| `tone` | string | Colour role of the stage. Set from a small fixed palette of roles, not free colour. |
| `icon` | "requests" \| "input" \| "pii" \| "tool" \| "output" \| "delivered" | Glyph before the name. Default follows position. |
| `examples` | Example[], optional | Up to three cards of what the stage caught. |
| `parts` | Part[], optional | Up to three rows of what the stage's passed items are made of, shown when there are no examples. |

Example: `{ id, title, snippet, match?, replace?, rule?, at?, code?, logo?, action?, resolved? }`.
- `snippet` is the caught text, shown in full where it fits.
- `match` is the span that triggered the stage; it is highlighted inside `snippet`.
- `replace` is the masked value shown in place of `match`. When `replace` is given, `match` is never shown.
- `rule` is a short label naming the rule that fired.
- `at` is a relative time label such as "2 min ago".
- `code` marks a snippet as a tool call; it is shown in monospace.
- `logo` is optional and identifies the tool a blocked call wanted. Use it only where it says something.
- `action` names the button offered on the card, such as "Allow once" or "Override".
- `resolved` is a short outcome word shown in place of the button once the action has been taken.

Part: `{ id, label, value, note? }`. Each part's bar is its share of the stage's `passed`, so parts should add up to that figure.

## Anatomy
In reading order, top to bottom:
1. Header: `title`, the agent tag when given, and the live indicator when `live` is set. The range switch sits at the trailing side when `ranges` has two or more entries.
2. Funnel: one row per stage, in order. Each row has the stage glyph, the stage label, an optional hint, a horizontal band whose length is the stage's share of intake, the count of items through, and the percentage of intake.
   - Blocked items appear as a band at the row's start and end.
   - Changed items appear as a band in the middle.
   - A thin taper joins each row's passed band to the next row, so the funnel reads as one flow.
3. Catch panel: below the funnel. It names the picked stage and its hint, then shows up to three example cards, or the parts rows when the stage has no examples.
4. Example card: title, snippet with the matched span marked, optional rule label and time, optional logo, and the action button on the trailing side. A card with `resolved` shows the outcome word in place of the button.

Each funnel row displays three figures at its trailing side: the count through, the percentage of intake, and the count stopped or changed with its verb when there is any.

## States
- **Stage idle:** not picked; row shows its bands and figures.
- **Stage picked:** the row carries the picked emphasis and the catch panel shows its catches. The pick persists when the pointer or focus moves on.
- **Stage with no catches:** the catch panel shows an empty-state line instead of cards; the parts rows show when `parts` is given.
- **Stage with zero blocked and zero changed:** no blocked or changed band and no verb figure; only the passed band shows.
- **Example resolved:** the action button is replaced by the outcome word.
- **Range switched:** all counts, bands and percentages update together; the bands and numbers ease to their new widths.
- **Live:** the live indicator shows in the header and the agent tag's mark is animated.
- **Empty stages list:** header and an empty-state message; no rows.
- **Single stage:** one row, full width.

Transitions: a change in any stage's counts animates the band widths and the numbers. A stage's catch cards are replaced when the picked stage changes; cards keep their slot positions.

## Interactions
- **Pointer, stage row:** picks the stage. Its catches show.
- **Pointer, range switch segment:** picks that range.
- **Pointer, card action:** fires `on_action` with the stage and example identities. Does not pick a different stage.
- **Keyboard, Tab:** moves through the range switch (when shown), then one stop for the stage list, then each card's action button in order.
- **Keyboard, Up or Down arrow inside the stage list:** moves to the previous or next stage and shows its catches.
- **Keyboard, Home or End inside the stage list:** moves to the first or last stage.
- **Keyboard, Enter or Space on a stage:** picks it, so its catches stay when focus moves on.
- **Keyboard, Left or Right arrow on the range switch:** picks the previous or next range.
- **Keyboard, Esc inside the stage list:** returns focus to the picked stage's row and keeps its catches shown.
- Long stage names, card titles and button labels shorten with an ellipsis and keep their full text as a tooltip.

## Motion (functional)
- On first view, each band grows outward from the middle of its row, one row after another in order, then settles.
- When counts change, bands ease to their new widths and numbers ease to their new values.
- A sheen passes across the bands, one row after another, down the funnel. It is decorative and continuous while the component is visible.
- Live indicator: a steady pulse. The agent mark may animate with it.
- With reduced motion requested, nothing moves: bands, numbers and indicators appear at their final values at once and the sheen is off.

## Accessibility
- The stage list has the listbox role. Each stage is an option whose accessible name states its label, its hint, the count through, the count blocked or changed with its verb, and the share of all intake. The share stopped is included in the name.
- The funnel graphic is decorative and hidden from assistive technology; the option names carry every number it shows.
- The catch panel is a polite live region, labelled by the name of the stage it shows. Changing the picked stage announces the new panel.
- A redacted value is shown only masked. The original text is never present in the rendered page, in the accessible name or in the tooltip.
- The range switch is a radio group. Its focus indication shows only for keyboard focus.
- Shortened text keeps its full value as a tooltip and in the accessible name.
- Every colour-coded meaning also appears as a word (verb, outcome, or label), never by colour alone.

## Responsive
- Each stage row keeps the same height whatever its data. The catch panel reserves three card slots, so switching stages does not move the layout.
- Names, snippets and hints shorten with an ellipsis.
- A long action label is capped in width so the snippet on its card stays readable.
- Narrow: the funnel becomes slimmer; the agent tag keeps its mark and the live indicator keeps its dot; the hint, the time labels and the parts' notes are hidden.
- At phone width the page never scrolls sideways; the component fits its container.
- Theme-aware: switches when an ancestor carries the dark marker (a dark class or a dark theme attribute on the root element). Colours come from the kit's tokens.

## Composition hints
Card for the container, segmented control for the range switch, listbox with option roles, progress-style bands, tooltip for shortened text, badge for verb figures, avatar-style mark for the agent tag, pulse indicator for live, card with action button for examples, number formatter for counts and percentages.

## Acceptance checks
1. Stages with intake 100, then passed 80, then passed 70 render three rows whose bands shrink in proportion; the trailing percentage of each row equals its passed divided by intake.
2. A stage with blocked 10 and changed 5 shows a blocked band at both ends of its row, a changed band in the middle, and the verb figure reads with its verb.
3. Picking a stage by pointer shows its catches in the panel; the pick persists when focus moves to another control.
4. Down arrow in the stage list moves to the next stage and shows its catches; End moves to the last stage; Home to the first.
5. Enter on a stage picks it; Esc inside the list returns focus to the picked row.
6. A card's action fires `on_action` with the stage and example identities, and after `resolved` is set the button is replaced by the outcome word.
7. A `replace` value is the only text shown for a redacted example; the original `match` text does not appear in the DOM, the accessible name or the tooltip.
8. Changing the range updates every stage's count, percentage and band width in the same change.
9. With `live` true the header shows the live indicator; with `live` false it does not.
10. With reduced motion requested, bands and numbers appear at their final values with no growth or sheen.
11. Each stage option's accessible name includes its label, the count through, its blocked or changed count with verb, and its share of intake.
12. At phone width there is no horizontal page overflow and the funnel rows, panel and cards remain readable.
13. A stage with no examples and with `parts` shows the parts rows in place of cards; the rows' shares add up to the stage's passed figure.

## Amendment: structure and demo

**Archetype: a vertical funnel with a catch panel beneath it.** Header across the top with the title and the range switch. The funnel rows stack beneath, one per stage, narrowing from the top row to the bottom row. The catch panel sits below the funnel, full width, with three card slots side by side.

**Parts that must exist**
- Header: title, agent tag, range switch at the trailing end.
- Funnel: six rows, each with glyph, label, hint, bands, through count, percentage and stopped-or-changed figure.
- Catch panel: heading naming the picked stage, then three card slots.

**Gallery demo (our own names and figures):**
- Agent tag: "Helpdesk assistant".
- Range switch: three ranges, "1h", "24h", "7d"; "24h" picked.
- Live indicator: on.
- Stages, in order:
  1. "Requests", intake, icon requests, no blocked, no changed. Through: 12,400, 100%.
  2. "Input screen", icon input, hint "Injection and jailbreak attempts", blocked 980 with verb "stopped". Through: 11,420.
  3. "Personal data mask", icon pii, hint "Cards, emails, phone numbers", changed 1,870 with verb "masked". Through: 11,420.
  4. "Tool call allowed", icon tool, hint "Allowlist, limits, scopes", blocked 640 with verb "denied". Through: 10,780.
  5. "Reply screen", icon output, hint "Policy and link checks", blocked 310 with verb "rejected". Through: 10,470.
  6. "Delivered", icon delivered, hint "What reached the person". Through: 10,470.
- Picked stage at rest: "Input screen". Its catch panel shows three cards:
  - Card 1: caught text an instruction-override attempt; rule label "Injection"; time "2 min ago"; action "Allow once".
  - Card 2: caught text a role-play bypass attempt; rule label "Jailbreak"; time "11 min ago"; action "Allow once".
  - Card 3: caught text with an embedded tag that tries to rewrite the system prompt; rule label "Injected system"; time "26 min ago"; action "Override".
- Parts demo for "Personal data mask" when shown: three parts, "Email addresses", "Phone numbers", "Card numbers", whose values add to its passed figure.
- Only the picked stage shows cards at rest. No card is resolved in the gallery.

**Visible at rest**
- Header with title, agent tag, live indicator and the three-range switch with 24h picked.
- Six funnel rows narrowing top to bottom, each with its figures.
- Input screen picked; three cards in the panel with action buttons.
- Blocked bands at the ends of the Input screen, Tool call and Reply screen rows; a changed band in the middle of the mask row.

**Acceptance checks (continued)**
14. The gallery shows six rows in the stated order, each row's percentage equal to its through count over 12,400.
15. The Input screen row is picked on first view and its panel shows three cards with the stated rule labels and actions.
16. The range switch shows three segments with 24h active; left and right arrows move the pick and change the figures together.
17. The live indicator is visible in the header at rest.
18. Each card's masked example shows its `replace` value only.
