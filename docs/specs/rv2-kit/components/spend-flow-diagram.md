# Spend Flow Diagram

Source item: affectUI Pro `components/token-flow` (functional reference only; see README).

## Purpose
Shows where an agent run's tokens and money went, as a three-column flow diagram. The left column lists what filled the prompt (sources), the middle column lists the models that were called, and the right column lists what came of the calls (delivered, retried, cancelled). Bands between the columns carry the amount that moved from one card to the next, so a reader can see at a glance which inputs drove cost, which model absorbed it, and how much was wasted on retries or cancelled calls.

Used as a cost panel beside a run's trace, or as a summary in a report after a run. It is not a step-by-step ordering of cost (that is a waterfall) and not a view of one context window (that is a fill grid).

## Data
| Field | Type | Meaning |
|---|---|---|
| `sources` | Source[] | Left column. Each source: `id`, `label`, `kind`, optional `color`, optional `avatar`, optional `apps`, optional `total`, optional `file`. |
| `models` | Model[] | Middle column. Each model: `id`, `label`, optional `logo`, optional `price`, optional `color`. |
| `outcomes` | Outcome[] | Right column. Each outcome: `id`, `label`, optional `tone`, optional `color`. |
| `links` | Link[] | The bands. Each link: `from`, `to`, `tokens`, optional `cost`. Runs source to model, or model to outcome. |
| `previous` | `{ tokens?, cost? }` | Totals of the last run. Shown as a change badge once the run is done. |
| `unit` | `"tokens" \| "cost"` | Controlled unit. What band widths and the headline figure show. |
| `defaultUnit` | `"tokens" \| "cost"` | Starting unit when the component manages its own switch. Default `"tokens"`. |
| `on_unit_change` | (unit) => void | Fires when the switch moves. |
| `streaming` | boolean | The run is still going. Changes motion (see Motion). |
| `title` | string | Name shown in the head. Default "Spend flow". |
| `height` | number | Diagram height. Has a default. Grows when a column holds more cards than fit. |
| `class_name` | string, optional | Extra class on the root so a host can set theme variables. |

`source.kind` is one of `system`, `user`, `agent`, `tool`, `file`, `memory`. It selects the icon and the accent for that card. `source.avatar` replaces the icon with a picture. `source.apps` is a list of `{ name, path?, icon?, color?, tile? }` shown as up to three overlapping logo tiles, followed by a `+N` for the rest of `total`. `source.file` is an extension string printed on the card.

`model.price` is a blended price per million tokens. Its details show the price per thousand. A model with no `color` is a neutral hub: its bands take the neutral tint. A model with a `color` shades its bands toward that color. A model with no `logo` shows the first letter of its label.

`outcome.tone` is `delivered`, `retried` or `wasted`. Delivered carries a positive mark, retried a cycling mark, wasted a negative mark.

Each link's tokens are summed when the same pair appears twice. Pairs not connected by a link are simply absent.

**Consistency rule:** a model's outgoing total should equal its incoming total. When it does not, the model's card is drawn as tall as the larger of the two sides.

**Stability rule:** ids must stay the same across updates while a run streams. Bands grow from their previous position; a changed id is treated as a new band that grows in from nothing.

## Anatomy
In reading order, top to bottom:
1. Head: the `title`; the headline figure with its unit word (for example "15K tokens" or "$0.74 spent"); the sub-figure of the other unit; the change badge against `previous` when the run is done.
2. Unit switch at the trailing side of the head: a two-option radio group, "Tokens" and "Cost in dollars".
3. Diagram body in three columns, left to right: source cards, model cards, outcome cards. Bands run only between neighbouring columns: source to model, model to outcome. A source never links straight to an outcome.
4. Card anatomy:
   - Source card: icon or avatar, label, a proportional bar showing the card's share, the amount in the current unit, and its share of the total ("35% of all").
   - Model card: logo or initial, label, the amount in the current unit, its share, and its price per thousand tokens.
   - Outcome card: tone mark, label, amount, share.
5. Band layer: filled bands whose widths are proportional to the link amount in the current unit.
6. Tooltip or label on the bands and cards: shows the full name when truncated.
7. Detail popover: opens from a selected card (see Interactions).

## States
- **Tokens mode / cost mode:** the switch selects which unit widths and figures use. Switching does not change the data.
- **Streaming:** `streaming` is true. A soft sheen moves across all bands; the figures keep updating.
- **Idle / done:** `streaming` is false. The sheen stops. The `previous` badge appears in the head when `previous` is given. The badge is green when the run is cheaper or smaller than `previous`, red when it is larger, and neutral when the figures are equal.
- **Card selected (details open):** the chosen card's bands stay lit, the rest of the diagram fades, and the detail popover is shown next to the card.
- **Card hovered or focused:** the card's path (its incoming and outgoing bands) is brought forward; unrelated bands fade.
- **No data:** no sources, models or outcomes. Head shows zeroes; the body shows an empty-state line; no bands.
- **Zero-amount card:** present in the columns at its full height slot but with a zero-width bar and a zero figure. It is not removed, so the layout stays stable as values change.
- **Overflow:** more than seven cards in one column. Cards switch to one-line rows and the diagram grows taller than `height`, up to its content.
- **Compact:** container narrower than the compact breakpoint. See Responsive.

## Interactions
- **Pointer, card:** activates it. Opens its details (see below). A second activation on the same card closes them.
- **Pointer, hover on card:** brings its path forward and fades unrelated bands and cards. Leaving restores the full view.
- **Pointer, unit switch:** moves the unit.
- **Pointer, outside an open detail popover:** closes it and releases the lit path.
- **Keyboard, Tab:** moves through the unit switch first, then every card, column by column (sources, then models, then outcomes).
- **Keyboard, Arrow Up or Arrow Down:** moves to the card above or below in the same column. Its path is brought forward, as on hover.
- **Keyboard, Arrow Left or Arrow Right:** moves to the nearest card in the column before or after. Keeps the vertical position where possible.
- **Keyboard, Home or End:** first source, or last outcome.
- **Keyboard, Enter or Space on a card:** opens the card's details. Again on the same card closes them.
- **Keyboard, Esc:** closes the details and releases the lit path, from anywhere in the diagram.
- **Keyboard, Arrow Left or Arrow Right on the unit switch:** moves between tokens and cost.

**Detail content:**
- Source card details: label, tokens and cost, share, and the models it fed.
- Model card details: price per thousand tokens, what came in (tokens and cost, by source) and what went out (tokens and cost, by outcome).
- Outcome card details: tokens and cost, share, and the models that produced it.

## Motion (functional)
- A wave of soft fill sweeps across all bands at once, from the leading side to the trailing side. It fades in, swells and fades out. While `streaming` is true the wave moves faster and small marks in the bands twinkle.
- Bands grow or shrink toward new widths. Figures on the cards roll toward their new values in step with the bands. The motion is smoothed by the clock, not the frame rate.
- New links grow in from zero width.
- Switching between tokens and cost eases every band to its new width.
- Hovering a card brings its path forward and fades the rest. Opening details uses a short lift of the popover.
- Reduced motion requested: no wave, no twinkle, no roll, no lift. Figures and widths change at once.

## Accessibility
- Each card is a button. Its accessible name states its label, its amount in the current unit, its share, and where it goes. Example of the shape: "Tool results, 182 K tokens, $0.87, 54 percent of all, to Model A 104 K, Model B 46 K, Model C 32 K". A model's name also states its price per thousand tokens.
- The details open as a labelled dialog placed beside the card. Esc or an outside click closes it.
- The unit switch is a radio group with the labels "Tokens" and "Cost in dollars".
- Bands, the wave and marks are decorative. Every number they show is also available on the card buttons.
- Focus indicators show only for keyboard focus.
- Unit changes and run-total changes are announced politely, at most once per settled change, not per animation frame.
- Figures announced are the settled values, not the intermediate values during a roll.

## Responsive
- Fills its container width. Height is `height` unless more cards need more room.
- At phone width, or in any container below the compact breakpoint, the component turns compact:
  - source cards show icon and number only;
  - outcome cards show icon and number only;
  - model cards show logo, name and tokens.
  - All three columns remain visible; the full information is shown on tap or Enter.
- Long names end with an ellipsis. The full name is in the card's tooltip, in its details, and in its button label.
- Dark theme: follows the host. It switches when an ancestor carries a dark-theme marker (a class or a data attribute on the root element).
- The component never causes horizontal page scroll at phone width. If the diagram is wider than its container, the diagram itself is the scrolling element, not the page.

## Composition hints
Card, toggle group (radio), numeric formatter for tokens and currency, proportional bar, change badge, popover or dialog, flow-band layer (SVG or canvas), logo tile with fallback initial, avatar, overlapping-tiles group with overflow counter, tooltip.

## Acceptance checks
1. With the demo data, the switch reads Tokens and the headline shows the total tokens; selecting Cost in dollars changes the headline unit and the band widths, and the card figures change to dollars.
2. A model whose incoming total is larger than its outgoing total is drawn as tall as its incoming side; the outgoing bands do not overflow the card.
3. A source never has a band to an outcome card; every band starts in one column and ends in the next.
4. Hovering a model card brings its incoming and outgoing bands forward and fades the others; leaving restores the full view.
5. Tab order: the switch first, then source cards, then model cards, then outcome cards, each column top to bottom.
6. Arrow Up and Arrow Down move between cards in one column; Arrow Left and Arrow Right move to a neighbouring column.
7. Enter on a card opens the detail dialog with focus inside it; Esc closes it and releases the lit path.
8. With `previous` given and `streaming` false, a lower total shows a favourable (green) change badge; a higher total shows an unfavourable (red) badge.
9. With `streaming` true, the wave moves faster than when idle and the figures keep updating; with reduced motion requested, nothing animates.
10. At phone width, the three columns are still visible; cards show their compact content; there is no horizontal page scroll.
11. A card with a zero amount remains in its column with zero width, and the layout of the other cards does not shift.
12. Changing an id while streaming causes that band to grow in from zero, and existing bands keep their positions.

## Amendment: structure and demo

**Archetype: three-column flow diagram with a head.** A head row carries the title, the headline figure, the change badge and the unit switch. Below it, a diagram body holds three columns of cards joined by filled bands.

**Parts that must exist**
- Head: title, headline figure with unit word, sub-figure, change badge when `previous` is set, unit switch at the trailing side.
- Source column, model column, outcome column, each a vertical stack of cards.
- Band layer between source and model columns, and between model and outcome columns.
- Detail popover for the selected card.

**Gallery demo (our own names and values):**
- Title: "Support reply".
- Sources: "Instructions" (kind system), "Customer message" (kind user), "Agent steps" (kind agent, zero amount), "Lookup results" (kind tool), "Attached file" (kind file, with a file extension of "PDF"), "Saved notes" (kind memory).
- Models: "Large model" (price high, neutral color), "Mid model" (price medium, colored), "Small model" (price low, colored).
- Outcomes: "Delivered" (tone delivered), "Retried" (tone retried), "Cancelled" (tone wasted, zero amount).
- Links: every source feeds the models in the amounts below; each model feeds one or more outcomes; the Large model's outgoing total equals its incoming total.
- Previous run: tokens and cost lower than the current run, so the change badge is favourable.
- Switch starts on Tokens.

**Visible at rest:**
- Head with the title, headline in tokens, sub-figure in dollars, a favourable change badge, and the unit switch on Tokens.
- Three columns of cards with bands; the Large model card is wider than the others in its column only by its label, not by its figures.
- The Cancelled outcome with a zero figure and no band into it.
- No card selected; no popover open; wave on idle (slow) if the host marks the demo as streaming, otherwise still.

**Acceptance checks (continued)**
13. The gallery head shows the title "Support reply", a tokens headline, the dollar sub-figure, and a favourable change badge.
14. The Cancelled outcome card shows zero and has no incoming band.
15. The Agent steps source card shows zero and has no outgoing band.
16. Selecting the Cost in dollars option updates the headline to a dollar figure and eases bands to new widths without a jump.
17. The demo has no source-to-outcome band at rest and no lit card.
