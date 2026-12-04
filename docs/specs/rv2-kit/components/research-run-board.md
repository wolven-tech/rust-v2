# Research Run Board

Source item: affectUI Pro `components/deep-research-progress` (functional reference only; see README).

## Purpose
Shows a research agent at work as two linked columns. On the left, the sources it is reading, each in a queue, reading, read or skipped state. On the right, the report it is writing, section by section, with each section showing what it is writing, which sources feed it and how many words it holds so far. A connector runs from the source being read to the section it feeds, so a person can see at a glance where the research is going. Used for long-running research, due-diligence and analysis runs where the wait is worth it only if the person can see progress and steer it.

## Data
| Field | Type | Meaning |
|---|---|---|
| `question` | string | What the agent was asked. Not shown on screen; it names the region for assistive technology. |
| `sources` | Source[] | What the agent has found, in the order found. Controlled by the host. |
| `sections` | Section[] | The report, in order. Controlled by the host. |
| `agent` | `{ id, name, model?, logo? }` | Who is researching. `id` draws a small deterministic mark; `model` and `logo`, when given, show as a tag. |
| `elapsed_seconds` | number | Seconds since the run started. Shown as a live clock while running. The component never keeps its own clock; the host updates the value. |
| `status` | `"running" \| "done" \| "stopped"` | Default `running`. See States. |
| `on_stop` | () => void, optional | When given, a stop control shows while running. |
| `on_deeper` | (section_id) => void, optional | When given, every section that is not done offers a dig-deeper action. |
| `on_open` | () => void, optional | When given, an open-report action shows once the run is done. |
| `min_rows` | number | Minimum visible height of the source list, in rows, chosen by the host. The list is never shorter than this nor shorter than its content. |
| `root_hook` | string, optional | Extra styling hook on the root, so a host can set the colour tokens for its own palette. |

Source:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Stable identity. The connector and the citation links are matched by this id. |
| `title` | string | Page or document title. Long titles shorten with an ellipsis. |
| `domain` | string | Site the source came from. Shown beneath the title. |
| `logo` | image reference, optional | Small mark on a tile. If `full` is also set, the logo fills the whole tile edge to edge instead. |
| `full` | boolean, optional | Logo is a complete app-style icon with its own background. |
| `color` | colour value, optional | Background of the letter tile used when no logo is given. |
| `status` | `"queued" \| "reading" \| "read" \| "skipped"` | Position in the reading lifecycle. |
| `quote` | string, optional | A short excerpt shown on the source's expanded card. |
| `mark` | string, optional | A short label shown on the expanded card as the source's role in the run. |
| `section_ids` | string[] | Sections this source feeds. Their logos stack beside the matching section summary once read. |

Section:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Stable identity. |
| `title` | string | Heading of the section. |
| `status` | `"queued" \| "writing" \| "done"` | Position in the writing lifecycle. |
| `summary` | string, optional | One-line summary shown beneath the title. |
| `words` | number, optional | Word count so far. Rolls up as it grows. |
| `cite_ids` | string[], optional | Source ids cited in this section. Shown as a count plus stacked logos. |
| `deeper` | boolean, optional | When true, the section carries a "dig deeper" tag. Separate from `on_deeper`, which makes the action available. |

## Anatomy
Two columns in a single card, read left to right on wide containers and top to bottom on narrow ones.

1. **Header row:** agent mark, agent name, model tag when given, the current activity word (for example "Reading"), elapsed clock, and the stop control while running.
2. **Source list (left column):** a scrolling list of source cards. Each card shows the logo tile, title, domain and a status mark. The source being read is marked with a live indicator and kept in view. Read sources show a completed mark. Queued and skipped sources are muted.
3. **Connector:** a line drawn between the source being read and the first section that is not yet done. It is redrawn whenever either end moves. It carries a moving highlight while the run is active.
4. **Report column (right):** an ordered list of section cards. Each card shows the status mark, number, title, summary or a waiting note, words so far, and citation logos. A section being written shows an active indicator; a finished one shows a completed mark.
5. **Source expanded card:** activating a source opens a small card beside it with its quote, mark and the sections it feeds. Only one card is open at a time.
6. **Footer row:** progress ring with the text "N of M sections written", the total source count, the total citation count and the total word count, each with an icon. On completion, the footer shows the word "Ready" in place of the clock, and the open-report action at its trailing end if `on_open` is given.
7. **Section dig-deeper tag:** shown on each section that is not done when `on_deeper` is given.

## States
- **Idle source:** queued, muted, no indicator.
- **Reading source:** active indicator, kept in view, the connector starts here.
- **Read source:** completed mark; its logo, if any, has moved into the citation row of the section it fed.
- **Skipped source:** muted with a skipped mark. Does not feed the connector.
- **Queued section:** muted, with a waiting note in place of the summary.
- **Writing section:** active indicator; word count increases; the connector points here when it is the first unfinished section.
- **Done section:** completed mark; no dig-deeper tag shown on it.
- **Run running:** clock visible; stop control visible.
- **Run done:** footer shows "Ready" in place of the clock; open-report action shows if given; no stop control; no active indicators anywhere; the connector is hidden.
- **Run stopped:** footer shows "Stopped" in place of the clock; every motion stops at once; stop control hidden; dig-deeper tags remain available if `on_deeper` is given.
- **Empty run:** no sources and no sections yet; both columns show a neutral waiting note; the footer reads zero of zero.
- **Expanded source:** one source card open beside its row; only one open at a time.

Only one source should be in the reading state at once. If the host marks several as reading, the component still renders each, but the connector goes to the first section that is not done.

## Interactions
- **Pointer, source card:** toggles its expanded card.
- **Pointer, section card:** no action by default; the section's dig-deeper tag acts on its own.
- **Pointer, stop control:** calls `on_stop`.
- **Pointer, dig-deeper tag:** calls `on_deeper` with that section's id.
- **Pointer, open-report action:** calls `on_open`.
- **Keyboard, Tab:** moves through the source list as one stop, then through each dig-deeper tag on open sections, then through the stop or open-report action.
- **Keyboard, Up or Down arrow inside the source list:** moves focus to the previous or next source and shows its expanded card.
- **Keyboard, Home or End inside the source list:** moves focus to the first or last source.
- **Keyboard, Enter or Space on a source:** keeps its expanded card open.
- **Keyboard, Escape:** closes the expanded card.
- **Keyboard, Enter or Space on dig-deeper or stop or open-report:** activates it.

## Motion (functional)
- The source being read shows a continuous active indicator. The source list scrolls to keep it visible.
- The connector runs continuously from the reading source to the section being written. It is a path that changes direction at each bend, with a highlight travelling along it.
- When a source becomes read, its logo moves from the source list into the citation row of the section it feeds.
- Counts (sources read, citations, words, sections written) roll to their new values rather than jumping.
- A section being written shows a turning indicator; when it finishes, the indicator becomes a completed mark.
- The elapsed clock advances with the host's value. The component does not schedule its own ticks beyond what it needs to render the clock.
- With reduced motion requested: nothing moves. Connector, indicators, highlights and roll-ups are removed; numbers and states change instantly.

## Accessibility
- The source list is a single-select listbox. Each option's accessible name includes the source title, its domain and whether it has been read.
- Section cards are announced by number, title and status in words.
- A polite live region announces what the agent is reading or writing now, and announces when the report is complete. It does not announce every count change; it announces at meaningful transitions.
- The footer progress reads as text, for example "2 of 5 sections written". Citation and word counts read as numbers with their labels.
- The connector and motion are decorative and hidden from assistive technology.
- Focus rings appear for keyboard focus only.
- Status is never conveyed by an icon alone; every status has a word in its accessible name.
- The region is named from `question`, for example "Deep research: <question>".

## Responsive
- On wide containers, the source list and report sit side by side. The report column is slightly wider than the source list.
- Long source titles and section titles end in an ellipsis; the full text is available to assistive technology and in the expanded card.
- The source list has a height that matches the report beside it, and it scrolls internally. Its bottom edge fades while more content lies below.
- On narrow containers, the report moves beneath the source list. The source list keeps its own fixed height. The connector is hidden in this layout. Dig-deeper tags stay visible.
- In footer rows, the text labels beside icons hide on narrow cards so counts stay on one line; screen readers still hear them.
- The component never causes horizontal page scroll at phone width.
- Supports light and dark themes. Dark mode applies when an ancestor is in dark theme through the rv2 theme seam.

## Composition hints
Card for the root, scrolling list with listbox roles, status marks, a connector or link layer that reads card positions at render time, a progress ring, number roll-up, logo tiles with a letter fallback, a small popover for the expanded source, a footer with icon-labelled counts, a live region.

## Acceptance checks
1. With one source in the reading state and two sections, the connector runs from that source to the first section whose status is not done.
2. Setting `status` to `done` removes every active indicator and the connector, shows "Ready" in the footer and shows the open-report action when `on_open` is given.
3. Setting `status` to `stopped` stops all motion and shows "Stopped" in the footer.
4. A source with `status` `skipped` is muted and never feeds the connector.
5. Activating a source opens exactly one expanded card; opening another closes the first.
6. Up and Down arrows move focus between sources; Home and End jump to the first and last source; Escape closes the expanded card.
7. The footer reads "N of M sections written" with N and M matching the section statuses.
8. With `on_deeper` given, every section not yet done offers a dig-deeper action that calls `on_deeper` with that section's id; a done section offers none. A section with `deeper` true also carries a tag.
9. With reduced motion requested, the connector, indicators and roll-ups are absent and the final values appear at once.
10. Every source option's accessible name contains its title, domain and read state in words.
11. At phone width there is no horizontal page scroll; the report sits beneath the source list and the connector is absent.
12. Changing a source's `status` from `reading` to `read` moves its logo into the citation row of the section it feeds.

## Demo (gallery, our own data)
Question: "How are seat-based pricing tools changing their usage limits?"
Agent: "Research assistant", model tag "Model A".
Elapsed: a fixed value shown as the clock.
Status: `running`.

Sources (eight), in order: "Billing overview" (`billing.example`, read), "Plan comparison notes" (`plans.example`, read), "Usage credits explainer" (`credits.example`, read), "Team seat changes" (`seats.example`, reading), "Overage policy" (`overage.example`, queued), "Enterprise pricing page" (`enterprise.example`, queued), "Analyst note on bundling" (`analyst.example`, queued), "Archived pricing snapshot" (`archive.example`, skipped).

Sections (five): "Plan structures in use" (done, word count fixed, cites three read sources), "How limits are priced" (writing, cites one read source and the reading source), "Overage terms" (queued), "Bundling trends" (queued), "What to watch next" (queued, `deeper` true).

Visible at rest:
- Eight source cards: three read, one reading, three queued, one skipped. The reading source is in view.
- Five section cards: one done, one writing, three queued.
- The connector from the reading source to "How limits are priced".
- Footer: "1 of 5 sections written", three citations counted, a running word count and the clock.
- Dig-deeper action on the writing and queued sections (not on the done one), with a tag on "What to watch next" only.
- No expanded source card open.
- Gallery shows no "Ready" and no stopped state.

Domains above are placeholders. Logos use letter tiles; no third-party marks.
