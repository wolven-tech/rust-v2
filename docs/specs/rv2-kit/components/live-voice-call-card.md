# Live Voice Call Card

Source item: affectUI Pro `components/voice-session` (functional reference only; see README).

## Purpose
A card that shows one live voice call between a person and an agent. It shows who is speaking right now, how loud each side is, the words of the latest exchange as they are spoken, and where the time went between the person finishing a sentence and the agent's voice starting. A running median of the agent's response time sits beside the call clock. Used inside a support or assistant screen while a call is in progress, or reopened after it ended.

## Data
| Field | Type | Meaning |
|---|---|---|
| `agent` | `{ id, name, color? }` | The agent on the call. `id` derives a stable visual mark for the agent. `color` tints the agent's lane and voice; default is the system accent. |
| `title` | string | Card heading. Defaults to `agent.name`. |
| `subtitle` | string, optional | Short statement of what the call is about, shown beside the heading. |
| `person_name` | string | The person's name on their lane and in the transcript. Default `"You"`. |
| `person_avatar` | string, optional | The person's image. Without one, the person's initial in a circle. The agent always shows its mark, never a photo. |
| `phase` | `"connecting" \| "listening" \| "thinking" \| "speaking" \| "ended"` | Where the call is. Drives the status badge, the agent mark, the lanes and the headline number. |
| `turns` | `Turn[]` | Oldest first. The last exchange is the transcript. Every agent turn counts toward the response-time median. |
| `levels` | `{ person?: number, agent?: number }` | Current loudness of each side, 0 to 1. Host updates it continuously; the component samples it on its own cadence into the lanes. |
| `initial_levels` | `{ person?, agent? }[]` | Recent loudness history, oldest first, one entry per sample. Lets a reopened call show its lanes already filled. |
| `started_at_ms` | number | Start of the call in epoch milliseconds. The call clock counts from here. |
| `budget_ms` | number | Target for voice to voice response time. Default is host-supplied; no built-in default is required by the spec. A response above it is over budget. |
| `paused` | boolean | Freezes the lanes and stops the call clock. Default false. |
| `on_pause_change` | `(paused: boolean) => void` | Fires when the person toggles pause. |
| `on_barge_in` | `() => void` | Fires when the person chooses to interrupt the agent. |
| `settings` | `SettingsSection[]` | Content of the settings menu. Each section has an optional title and a list of items. |
| `show_transcript` | boolean | Shows the words of the latest turn above the lanes. Default true. |
| `class_name` | string, optional | Extra class for the root element. |

Turn:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Stable key. |
| `speaker` | `"person" \| "agent"` | Who spoke. |
| `text` | string | Full text of the turn. |
| `spoken` | number, optional | Count of words already spoken. Words past this count are shown faint. Absent means fully spoken. |
| `interrupted` | boolean, optional | The turn was cut off by the person. Shown as a stopped turn. |
| `response_ms` | number, optional | Agent turns only. Time from the end of the person's speech to the first sound of the agent. |
| `latency` | `{ endpoint, transcribe, model, voice, network }`, optional | Agent turns only. Milliseconds spent in each stage of the response. The five parts sum to `response_ms` when both are given. |

SettingsSection: `{ title?, items: SettingsItem[] }`. SettingsItem: `{ id, label, icon?, checked?, on_select? }`. An item with `checked` set shows a check mark and keeps the menu open after selection; an item without it closes the menu when chosen.

## Anatomy
In reading order, top to bottom:
1. Header: the agent's mark and name, then the subtitle when given, then a status badge at the trailing side. A settings control sits at the far trailing end.
2. Lanes: one lane per side. The agent's lane and the person's lane each show a series of vertical bars, newest at the trailing edge, rising from a shared centre line. The person's lane is above the line and the agent's below, or the reverse, but never mixed. Each lane carries its side's name.
3. Transcript line (when `show_transcript` is true): the latest turn, with the speaker's name, the words, and the agent's words faint until spoken.
4. Latency bar: a single horizontal segmented bar split into the five latency stages, sized to the latest agent turn's `response_ms`. Beside it, the number of milliseconds, a label that the total is under or over `budget_ms`, and the agent's mark.
5. Latency legend: one labelled entry per stage with its milliseconds and its share of the total.
6. Footer: the elapsed call time, the count of agent turns, the median response time across all agent turns, a pause toggle and a barge-in button.

Between the lanes and the footer, the headline number of the latest response is shown large while the agent is thinking, with a small caption "voice to voice".

## States
- **Connecting:** badge reads connecting. Lanes are empty and flat. Call clock is shown as not yet started. Pause and barge-in are disabled.
- **Listening:** badge reads listening. Person's lane moves with `levels.person`; agent's lane is flat. The latest transcript turn is the person's, or the agent's last turn if the person has not yet spoken.
- **Thinking:** badge reads thinking. The agent's lane shows a shimmer moving along it. The headline number counts up from zero while the response accrues. The latency bar fills stage by stage as the latest agent turn's stages are known; before that it shows only the elapsed part.
- **Speaking:** badge reads speaking. Agent's lane follows `levels.agent`. The agent's words in the transcript firm up from faint to full as `spoken` advances. The latency bar shows the completed response.
- **Ended:** badge reads ended. Lanes stop moving and keep their last frame. Call clock stops. Pause and barge-in are disabled. Transcript and latency remain readable.
- **Paused:** lanes stand still, the call clock stops, and the pause control reads resume with its pressed state set. Status badge still shows the call phase.
- **Over budget:** when the latest agent response is above `budget_ms`, the status badge and the latency pause-style marker take the warning emphasis and the number carries a label "over budget".
- **Under budget:** the number carries a label stating how far under budget it is.
- **Interrupted turn:** a turn with `interrupted` shows its text with a stop marker and the speaker's words are not completed.
- **No turns:** transcript and latency bar are omitted; the headline number shows a dash; the median reads a dash.
- **Settings menu open:** a popup menu of the settings sections; items with `checked` show a check mark.

Transitions: `phase` changes update the badge, the mark, the lanes and the headline number together. A new turn appends to the transcript and, when it is an agent turn, enters the median.

## Interactions
- **Pointer, pause control:** toggles pause. Calls `on_pause_change(!paused)`.
- **Pointer, barge-in control:** calls `on_barge_in`. Disabled while the call is ended or connecting.
- **Pointer, settings control:** opens the settings menu. Pressing outside closes it.
- **Pointer, settings item:** runs its `on_select`. If the item has `checked`, the check toggles visually and the menu stays open; otherwise the menu closes.
- **Pointer, latency segment or legend entry:** highlights that stage's slice and its legend entry together.
- **Pointer, lane:** no action.
- **Keyboard, Tab:** moves through the settings control, the latency segments, the pause control and the barge-in control, in that order. Lanes are not in the tab order.
- **Keyboard, Enter or Space:** presses a button, opens the settings menu or selects a menu item.
- **Keyboard, Up or Down, Home, End:** move focus within the open settings menu. Home and End go to the first and last item.
- **Keyboard, Escape:** closes the settings menu and returns focus to the settings control.
- Pause and barge-in are not operable while disabled.

## Motion (functional)
- Each new level sample adds one bar to the lane. The bar grows in from the centre line; the earlier bars slide toward the leading edge so the newest sits at the trailing edge.
- While the agent is thinking, a shimmer moves along the agent's lane. The headline number counts up.
- The agent's mark twinkles while it is thinking or speaking.
- Words in the transcript move from faint to full as they are spoken.
- Reduced motion requested: bars appear at full height at once, lanes step to the new frame instead of sliding, and shimmer and twinkle are off. Counting of the headline number is replaced by the final value.

## Accessibility
- The status badge is a live region that announces phase changes politely.
- Each completed turn is announced once when it ends, with the speaker's name and its text. Words are never announced one by one.
- Lanes are decorative and hidden from assistive technology. Their meaning is carried by the status badge and the latency labels.
- Each latency segment is a button-like control whose accessible name says the stage, its milliseconds and its share, e.g. "Model: 220 ms, 35% of the wait".
- Pause is a toggle button reporting its pressed state; its name stays "Pause" and does not change to "Resume".
- The headline number's label states the total and whether it is under or over budget in words.
- The settings menu follows the menu pattern: a menu role, menu items, checkable items with their checked state announced.
- Focus order follows the reading order of the controls.

## Responsive
- The card keeps a stable height between phases. Transcript shows at most the newest two lines of text per turn; longer text is truncated with an ellipsis and remains in full in the accessible name.
- The latency legend reserves its space while measuring so the card does not jump when entries wrap.
- At narrow widths, the agent and person names move above their transcript lines, the subtitle is hidden, and the legend wraps onto several rows.
- The page never scrolls sideways at phone width.
- Theme-aware: follows the host's light or dark setting.

## Composition hints
Card, header with status badge, avatar or initial circle, lanes drawn as bars, segmented bar with labelled legend, toggle button, icon button with popup menu, live region, number formatter, time formatter.

## Demo
Gallery demo: one card showing a call in progress. Our own names and values:
- Agent: "Relay" (support assistant). Person: "Dana".
- Subtitle: "Invoice question".
- Phase: listening. Five turns in the transcript. The latest person turn reads, in our own words, a question about a duplicate charge. The previous agent turn answers it.
- Latency of the latest agent turn: stages endpoint, transcribe, model, voice and network, with values that sum to the response time. The budget in the demo is set to a value below that response time so the card shows the over-budget state.
- Call clock at a settled value; median response shown across the five turns.
- Pause control not pressed. Barge-in control enabled.
- Settings menu closed.

Visible at rest: header with badge reading listening, lanes with some filled bars, transcript line, latency segmented bar with legend, footer with clock, turn count, median and both controls.

## Acceptance checks
1. With `phase` set to thinking, the agent's lane shows the shimmer and the headline number counts up from zero to the final response time.
2. Changing `phase` from thinking to speaking updates the badge, the mark and the lanes in one update, with no stale badge text.
3. A response above `budget_ms` shows the over-budget label and the warning emphasis; one at or below it shows the under-budget label.
4. Each latency segment, when activated by pointer or keyboard, highlights its slice and its legend entry together.
5. The latency segments' accessible names include the stage, milliseconds and share of the wait.
6. Pressing pause calls `on_pause_change` with true; the pause control reports pressed; the lanes and the call clock stop; pressing again calls it with false.
7. Barge-in calls `on_barge_in` and is disabled when `phase` is connecting or ended.
8. An item in settings with `checked` shows a check and keeps the menu open after selection; an item without it closes the menu.
9. Escape closes the settings menu and returns focus to the settings control.
10. A completed agent turn is announced once with its speaker and text; words are not announced individually.
11. The status badge change is announced politely.
12. With `show_transcript` false, the transcript line is absent and the latency bar and footer remain.
13. With `phase` set to ended, lanes hold their last frame and both controls are disabled.
14. Reduced motion requested: no shimmer, no sliding; the headline number shows its final value at once.
15. At phone width there is no horizontal page overflow; names sit above their transcript lines and the legend wraps.
16. With no turns, the headline number and median show a dash and the transcript and latency bar are omitted.
