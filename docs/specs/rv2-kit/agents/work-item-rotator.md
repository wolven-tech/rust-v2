# Work Item Rotator

Source item: affectUI Pro `components/agent-issue-stack` (functional reference only; see README).

## Purpose
A compact spot that shows what the agents are working on now, one work item at a time, advancing by itself. It answers "what are they on right now" in a dashboard corner, a sidebar or a landing section where a full list would be too much. Each item says what the work is, where it lives (pull request, merged change or branch), how urgent it is, how many users it touches or how large the change is, and which agent owns it.

## Data
| Field | Type | Meaning |
|---|---|---|
| `items` | Item[] | Work items in the order they come up. The first item is the one in front on mount. |
| `variant` | `"stack" \| "cycle"` | Presentation. Default `"stack"`. |
| `auto_advance` | boolean | Moves to the next item by itself. Default on. |
| `interval_ms` | number | How long each item stays in front. Default 3200. Values below 1200 are clamped to 1200. |
| `label` | string | Accessible name of the region. Default "Issues". |
| `on_change` | (item, index) => void | Fires whenever the item in front changes, whether by timer or by the person. |
| `class_name` | string, optional | Extra class on the root. |

Item:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Stable identity. Also seeds the owner's generated mark. |
| `title` | string | Short statement of the work. Shown on one line. |
| `text` | string, optional | Up to two short sentences: what happened and what the agent is doing about it. |
| `icon` | glyph, optional | Marks the kind of work (fix, feature, upgrade, docs, and so on). |
| `color` | string, optional | Tint of the icon tile. |
| `ref` | `{ kind: "pr" \| "merged" \| "branch"; label: string }`, optional | Where the work lives. |
| `time` | string, optional | Relative time the item last moved, such as "4 min ago". Shortened to fit. |
| `priority` | `"urgent" \| "high" \| "medium" \| "low"`, optional. Default `"medium"`. | Urgency. |
| `users` | number, optional | Number of users the work touches. |
| `diff` | number or `{ add, del }`, optional | Size of the change. A number is shown as a total; the object shows additions and removals separately. |
| `owner` | `{ id, name, color?, working? }`, optional | The agent on the work. `working` marks it as actively in progress. |

Demo data for the gallery uses six items of our own: one pull request with a high priority and a user count, one feature branch with added and removed lines, one merged docs change at low priority, one branch under an urgent watchdog, one pull request at medium priority with a user count, and one pull request with a user count and a different owner. Each owner has a distinct name and colour. Exactly one owner is marked working at rest, and it is the owner of the urgent item.

## Anatomy

### Stack variant
1. Region with the label.
2. Card stack: the front card in full; the cards behind it peek out above, smaller and fainter, like stacked toasts.
3. Front card, read top to bottom: reference row (kind icon and label, then the relative time at the trailing side), title, text, a footer row of priority, users or diff, and the owner.
4. Controls row beneath: a Previous issue button, a counter reading the position as "n / total", and a Next issue button.

### Cycle variant
1. Region with the label.
2. A strip above the open card showing the previous item, and a strip beneath showing the next item. Each strip shows the kind tile, title and, when it fits, the reference.
3. Open card: the same content as the stack's front card.
4. Controls row, as in the stack variant.

### Shared parts
- Reference row: kind icon and label. Kinds: pull request (with its number), merged pull request (with its number and a merged marker), branch (with the branch name).
- Priority: a signal of one, two or three lit bars. Urgent lights all three in a warning colour. Each bar set has the word for its level as text beside it and in a title with the full wording.
- Users: a count with a text label, shortened for large numbers (for example 12.4K).
- Diff: added and removed counts, each with a sign and a text label.
- Owner: a generated mark derived from the owner's id in the owner's colour, followed by the owner's name. When `working` is set, the mark animates and the line reads "<name> is on it".

## States
- **Front:** one item is in front and fully readable; every other item is behind it or in a strip.
- **Advancing:** the front item leaves and the next one takes its place. Advancing happens on a timer, or when the person presses Next or Previous or swipes.
- **Paused:** entered by hover, focus within the region, or a hidden document tab. The timer stops and resumes when the pause ends. A reduced-motion preference also keeps it still.
- **Stopped by the person:** the person moves the position manually. Automatic advance resumes only if it was enabled and the pause conditions have ended.
- **Single item:** no controls for moving are needed; the counter reads "1 / 1" and nothing advances.
- **Empty:** no items. The region shows nothing in the card area and the counter reads "0 / 0". Both buttons are disabled.
- **Working owner:** the owner's mark animates and the owner line reads "is on it".
- **Not working owner:** the mark is static and the line names the owner only.
- **Missing optional fields:** an item without `text`, `ref`, `users`, `diff`, `owner` or `priority` omits that element without leaving a gap. An item without a priority shows the medium level.

## Interactions
- **Next issue / Previous issue buttons:** move the position forward or back, wrapping at the ends.
- **Keyboard, Tab:** the region has one tab stop on the stack's controls. Arrow keys move to the next and previous item. Home goes to the first item and End to the last.
- **Swipe, stack variant:** a horizontal swipe on the front card moves forward on a leftward swipe and backward on a rightward swipe. A swipe that does not pass a minimum distance is treated as a tap and does nothing.
- **Cycle strips:** activating a strip moves that item into the open position.
- **Hover and focus:** pointer hover over the region, or keyboard focus anywhere inside it, pauses automatic advance. Leaving the region without focus resumes it.
- **Hidden tab:** automatic advance pauses while the document is hidden and resumes when it is visible again.
- **Each change:** any change of the item in front fires `on_change` once with the item and its index.

## Motion (functional)
- **Stack:** the front card slides down and fades out; the card behind it moves forward into the front position while the cards behind it step up one place, each a little smaller and fainter than the card in front of it.
- **Cycle:** the strip above grows into the open card while the open card folds into the strip below; the content of the new card blurs in once it has grown.
- **Owner mark:** when `working` is set, the mark animates across its cells. This is the only continuous motion beyond the timer.
- **Reduced motion:** all transitions apply instantly, the twinkle stops, and automatic advance is off.

## Accessibility
- The region carries the `label` as its accessible name and exposes the carousel role.
- Each item is a slide. Its accessible name is its position and its title, for example "2 of 6: Add CSV export to the billing page". The name does not include the text or the counts beyond position and title.
- Only the front item is announced. A change of front item is announced politely only while the region is paused; during automatic advance it is not announced.
- Previous and Next are labelled "Previous issue" and "Next issue". The counter is text.
- Focus ring is visible only for keyboard focus.
- Priority, users and diff each have a text label next to their icon, and a title with the full wording. Priority is never conveyed by colour or bar count alone.
- The working state is in the owner line as words, never by animation alone.
- Strips in the cycle variant are real buttons with names that include the title.
- Hover or focus pause means no item moves away while a person is reading it.

## Responsive
- Designed for phone width and narrower, and for containers smaller than the page. The front card keeps its layout while it grows in the cycle variant.
- Long titles end in an ellipsis after one line. Text stays at most two lines. A long branch name shortens before the time does.
- In a narrow container (the compact breakpoint the design defines for the cycle strips) the cycle strips show only the kind tile and the title.
- Card height is fixed so the layout does not jump between short and long items.
- No horizontal scrolling of the page at phone width.
- Light and dark themes follow the host: dark applies when an ancestor carries the dark class or the dark theme attribute.

## Composition hints
Carousel region with slide roles, card stack, card with title and text, icon tile, reference badge, signal bars, count formatter with short forms, diff counter, owner mark, twinkling mark animation, prev/next buttons, live region for pauses, swipe gesture handler, interval timer with pause and resume, visibility listener.

## Acceptance checks
1. With six items and default interval, the front item changes to the next item after the interval and the counter moves from "1 / 6" to "2 / 6".
2. Hovering the region stops the timer; the front item does not change while the pointer is inside. Leaving resumes it.
3. Focusing a control inside the region stops the timer; blurring the region resumes it when no other pause applies.
4. Next from the last item wraps to the first; Previous from the first wraps to the last.
5. Home and End move to the first and last items; arrow keys move one step.
6. A horizontal swipe on the stack's front card past the minimum distance moves forward on a leftward swipe and back on a rightward swipe; a short movement does nothing.
7. `interval_ms` of 500 is treated as 1200.
8. An item with `priority` "urgent" shows all three signal bars lit and the word "Urgent" in text.
9. A `diff` given as `{ add: 214, del: 12 }` shows added and removed counts with text labels; a `users` value of 12400 shows "12.4K".
10. The owner marked `working` shows the owner line "<name> is on it" and its mark animates; with reduced motion requested the mark is static.
11. With `variant` "cycle", the item behind and the item ahead appear as strips above and below the open card; activating a strip makes that item the open card.
12. In a narrow container, cycle strips show only the kind tile and the title.
13. `on_change` fires exactly once per change of front item, including changes made by the person.
14. With reduced motion requested, automatic advance is off and transitions apply instantly.
15. At phone width there is no horizontal page overflow and a long title ends in an ellipsis after one line.
16. An empty `items` list renders the region with a counter of "0 / 0" and both controls disabled.
