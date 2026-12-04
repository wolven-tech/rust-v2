# Delegated Run Chat

Source item: affectUI Pro `screens/ai-chat-agents` (functional reference only; see README).

## Purpose
A chat screen where one prompt is handed to a small team of agents and the person watches the team work at the same time as reading the conversation. The chat sits in a narrow column; the team is laid out on a canvas beside it, one card per agent under a coordinating card. When an agent cannot continue without the person (a missing connection, an approval before sending, a failed step), the screen says so in the chat, and the person answers either in the chat or on that agent's card. Either answer moves the run on in both places.

Use it when the person needs to see who is doing what while a run is in progress, not only the final answer. Not for a large multi-level run with traces and cost detail (that is a separate orchestration view), and not for a chat whose answers are primarily charts.

## Data
| Field | Type | Meaning |
|---|---|---|
| `prompt` | string | The request the screen opens with. Playing the sample run uses it as the first message. An empty value starts with the team idle. |
| `on_prompt` | (prompt: string) => void | Fires when the person sends a prompt. The host starts its run here and feeds its agents, steps and blocks back into the screen. |
| `on_resolve` | (agent, block, action) => void | Fires when the person answers a block. The same answers appear in the chat (full wording) and on the agent's card (short wording). Either one moves both on. |
| `chats` | Chat[] | Conversations listed in the sidebar. |
| `loading` | boolean | Shows placeholder lines in the chat and placeholder cards on the canvas. |
| `empty` | boolean | No run yet. The team is shown idle and the assistant offers a first prompt. |
| `workspace` | string | Name shown in the sidebar header. Default: "Harbor Co". |
| `on_navigate` | (label: string) => void | Fires with the label of a sidebar item. |
| `class_name` | string, optional | Extra class on the root. |

Run structure supplied by the host:

| Field | Type | Meaning |
|---|---|---|
| `orchestrator` | Agent | The coordinating unit. One per run. |
| `agents` | Agent[] | Units the orchestrator hands work to. Each has a role name, a one-line description, a model label, a status and a current step list. |
| `blocks` | Block[] | Items that wait for the person. Each has an owner agent, a tone (`wait` or `error`), a question or message, and a set of answers. |

Block answers are supplied as pairs of full and short labels (for example "Link the account" in the chat, "Link" on the card; "Skip this step" in the chat, "Skip" on the card). The host decides which answers a block offers.

## Anatomy
The screen has three columns when the sidebar is open and two when it is folded. The sidebar is folded at start.

1. **Sidebar (optional):** workspace name, a list of chats, and the entries of the app's sections. Folding it hides the labels and leaves icons.
2. **Chat column:** fixed narrow width. From top to bottom:
   - Header: the assistant's name, a control to start a new chat, and an icon for run history.
   - Thread: the person's prompt bubble, then the assistant's messages. Messages from the assistant may embed a block: a short statement, the owning agent's name as a chip, and the answer buttons.
   - Composer at the foot: a text field with a placeholder, slash-command and attach affordances, a mode switch (for example "Auto") and a send control.
3. **Canvas:** fills the remaining width. Contains:
   - Run bar at the top: the prompt the run is for, a progress counter ("N of M done"), and a status tag that shows "Needs you" when any block is open.
   - Team diagram: the orchestrator card at the top centre; a connector from it to each agent card beneath; each agent card shows role name, state word, model label, one-line description, and its current step list. Blocks render as their own card directly under the owning agent card, joined to it by a connector.
   - Canvas controls at the foot: zoom in, zoom out, fit-to-team, and reset.
4. **Steps panel (opens on demand):** a panel that slides over the right edge of the canvas. Shows the agent's name, its role and state, a step count, the list of steps with a per-step word ("Done", "Working", "Waiting"), and any open block as a card. The team diagram stays where it is behind the panel.

## States
Agent state words, shown in the card and in its accessible name:
- **Idle:** no step has started. Card is de-emphasised; the step area reads "Waiting for its turn" or "Nothing yet".
- **Working:** the card is at full emphasis; a moving light runs along its connector from the orchestrator.
- **Needs you:** a block is open on this agent. The card carries the attention tag; its block card appears beneath it and the connector becomes dashed.
- **Done:** the card is settled; its steps show completed marks.
- **Failed:** an error block is open on this agent. Failure wording replaces the attention wording.

Run-level states:
- **Empty:** orchestrator idle, all agents idle, chat holds only the assistant's offer of a first prompt. Run bar shows zero done.
- **Running:** orchestrator working; the assistant's reply streams in a few words at a time.
- **Waiting on the person:** at least one open block. The run bar shows the "Needs you" tag; the Agents tab on narrow screens shows an attention mark.
- **Complete:** all agents done; the run bar counter reads "N/N done" and the tag is removed.
- **Loading:** placeholder lines in the chat; placeholder cards on the canvas; nothing is interactive except the composer.

Block states:
- **Open (wait tone):** attention wording; buttons enabled.
- **Open (error tone):** failure wording; buttons enabled. Retry and Skip are typical answers.
- **Answered:** the block disappears from the canvas and from the chat's active area; its connector returns to solid; the owning agent resumes with its next step (or completes if none remain). The chat keeps a short line recording the answer.

## Interactions
- **Send a prompt:** Enter in the composer sends it; Shift+Enter inserts a line break. Sending calls `on_prompt` and clears the composer. Empty text does not send.
- **Click or activate an agent card:** opens its steps panel. A second activation closes it. Clicking the canvas background does not close it.
- **Click an answer on a block in the chat:** calls `on_resolve` with the agent, the block and the answer; the same block on the card is answered too.
- **Click an answer on a block on a card:** same as above, using the short answer set.
- **Canvas zoom controls:** zoom in and out by fixed steps; fit-to-team re-fits all cards into the visible canvas; reset returns to the default scale. Pan is by dragging the background.
- **Auto-glide:** when a new block opens on a card that is outside the visible canvas, the canvas glides to bring that card into view and the card briefly highlights once.
- **Sidebar fold control:** toggles between folded and open. Choosing a sidebar item calls `on_navigate` with its label.
- **Mode switch in composer:** changes how the host runs the next prompt; the screen itself does not act on the value.

## Keyboard
- **Tab:** moves into the team canvas as one stop (the first agent card), then into the buttons of an open block when focus is on its agent.
- **Left or Right arrow:** moves focus along the agent cards within the same tier.
- **Up or Down arrow:** moves focus to the orchestrator and back down to the first agent.
- **Enter on an agent card:** opens its steps panel. Enter again closes it.
- **Esc:** closes the steps panel and returns focus to the card that opened it.
- Focus rings show only for keyboard focus, not for pointer focus; the composer never shows a focus ring for pointer focus.

## Motion (functional)
- Each agent has its own identity colour used for its mark, its connector and its light. Colour is never the only carrier of meaning: the state word always appears.
- A moving light travels along the connector to each agent that is working, from the orchestrator toward the agent, then clears.
- A new block drops in beneath its agent card. Its connector turns dashed while the block is open and returns to solid when answered.
- When an attention block opens on an off-screen card, the canvas glides to it. The card then glows once.
- When an attention block opens, one brief decorative pulse plays on the card, then stops.
- The assistant's words arrive a few at a time rather than all at once.
- Reduced motion: no glides, lights, waves, glows or streaming. Content appears at its final state immediately.

## Accessibility
- Each agent card is named with role, state word and, if any, what it is waiting for, for example "Research, needs you, waiting for account link".
- The orchestrator is named with its role and state.
- Block answers form a labelled group ("Answers for Research") with the same buttons in the chat and on the card. Activating one answer in either place updates both.
- The thread is a live region. New assistant messages and newly opened blocks are announced politely. Streamed words are not announced one by one; the complete message is announced when it settles.
- Run progress counter is announced when it changes.
- Canvas zoom controls have text labels.
- The steps panel is a labelled region. Opening it moves focus into it; closing it returns focus to the opener.
- Phase and state are always stated in words, never by colour or icon alone.

## Responsive
- Wide screens: sidebar folded at start; chat column fixed narrow width; canvas takes the rest and fits the team on first render.
- Narrow screens (below the point where the chat and canvas can sit side by side): the chat and the agents become two tabs at the top of the screen. The Agents tab carries an attention mark while any block is open.
- Phone width: agent cards stack vertically in tier order, one below another; each card takes the full width. The screen does not scroll sideways; the canvas scrolls within its own region if needed.
- Chat width is constant across widths within a band; the canvas absorbs the change.
- The steps panel takes the full width on phone-sized screens and returns to the right edge above that.
- Theme-aware: follows the host's light or dark setting, whether it comes from a parent's class or a data attribute on the root.

## Composition hints
Sidebar with section list, chat thread with message bubbles and embedded action blocks, composer with mode switch, canvas with zoom controls, team diagram with cards and connectors, orchestrator card, agent card with step list, attention and failure tags, slide-over panel, tabs for narrow screens, live region, placeholder skeletons.

## Acceptance checks
1. With `empty` set, the chat shows only the assistant's first-prompt offer, the run bar reads zero done, and every agent card is in the idle state.
2. Sending a non-empty prompt calls `on_prompt` once with the exact text; empty or whitespace-only text does not call it.
3. With an open attention block on an agent, the run bar shows the "Needs you" tag and the agent card shows the waiting state word.
4. Clicking an answer in the chat moves the block off the canvas and marks the card's state as updated in the same render; `on_resolve` receives the agent, the block and the chosen answer.
5. Clicking the same answer on the card (short label) produces the same `on_resolve` call and the same visual result.
6. Clicking an agent card opens the steps panel with that agent's name, state word and step count; Esc closes it and returns focus to the card.
7. Tab from the composer reaches the team canvas as one stop; Left and Right move between agent cards; Up goes to the orchestrator.
8. A block opening on an off-screen card causes the canvas to bring that card into view.
9. With `loading` set, chat lines and canvas cards show placeholders, and only the composer is interactive.
10. At phone width there is no horizontal page overflow; Chat and Agents appear as two tabs; the Agents tab shows an attention mark when a block is open.
11. Reduced motion requested: no glide, no light travel, no streaming; final content shown immediately.
12. Each agent is announced with its role, state word and waiting reason; a block's answers are a labelled group in both places.
