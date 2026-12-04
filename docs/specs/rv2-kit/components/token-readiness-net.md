# Token Readiness Net

Source item: affectUI Pro `components/petri-net` (functional reference only; see README).

## Purpose
A diagram of parallel work that has to wait on other work. Places hold tokens; steps (transitions) fire only when every input place holds a token, then take those tokens and put one into each output place. A person can watch a run move, see at a glance which step is blocked and on what, and see which step is waiting for a human decision. Used for multi-agent or multi-team plans where the order is a dependency graph rather than a single line.

## Data
| Field | Type | Meaning |
|---|---|---|
| `run_name` | string | Name of the run, shown in the head. |
| `places` | Place[] | The states a token can rest in. |
| `transitions` | Transition[] | The steps. Each names its input and output places. |
| `auto_run` | (string \| string[])[] | Transition ids to fire without a person, in order. An inner array fires its members together. Each entry waits until it can fire. |
| `loop` | boolean, default true | When the run completes, it restarts from its starting token state. |
| `step_duration` | number, optional | Milliseconds a plain step takes to move its tokens. A step with an agent works for longer than a plain step. Host-tunable; the implementer chooses the default. |
| `on_fire` | (transition_id: string) => void, optional | Called each time a transition fires. |
| `class_name` | string, optional | Extra class on the root, used to set colour variables from outside. |

Place:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Identity. |
| `label` | string | Name of the state, e.g. "Schema ready". |
| `column`, `row` | number | Position on a grid. Half steps are allowed so a join can sit between two rows. |
| `tokens` | integer, default 0 | Tokens held at start. |
| `kind` | `"normal" \| "end"` | An `end` place is drawn as the final state and shows a completion mark once a token arrives. |

Transition:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Identity. |
| `label` | string | The step's name. |
| `column`, `row` | number | Position on the same grid. |
| `inputs` | string[] | Place ids. The step fires only when each listed place holds at least one token. |
| `outputs` | string[] | Place ids that receive one token each when the step completes. |
| `agent` | `{ id, name, color? }`, optional | Who does the step. The name is shown on the card; the colour tints the card's agent tile. |
| `person` | `{ name, photo? }`, optional | Makes the step a human decision. It waits for approval rather than running on its own. |

The net must be consistent: every id in `inputs` and `outputs` names a place. Behaviour for a dangling id is not defined by this spec; the implementer should reject it at construction.

## Anatomy
In reading order, top to bottom:
1. Head: the run name at the leading edge; a live token counter ("tokens in flight"); a fired counter ("N/M fired", where M is the transition count); Pause and Reset controls at the trailing edge.
2. Canvas: a grid of places (circles) and steps (cards). Columns alternate between places and steps so every arc runs left to right. Arcs are plain lines with a head on the target.
3. Place: a circle with its label beside it. Tokens are drawn inside as small dots; the count is conveyed by the dots and by a title. An end place has a completion mark once a token has arrived.
4. Step card: a leading tile that identifies the agent (tinted, with a small mark) or the person (photo or initials). The step name. A line stating how many inputs currently hold a token, such as "1/2 inputs". A progress ring whose fill tracks that count. A state word in the foot.
5. Arcs: lines from each input place into the step, and from the step into each output place. Arcs stay grey at rest.
6. Step detail popover: opens from a step card. Lists what the step needs (each input with its current token status) and what it gives (each output). Shows the state word and, when the step can fire, a Fire action for an agent step or an Approve action for a person step.

## States
Transition (step) states, shown as the state word on the card:
- **Waiting for inputs:** at least one input lacks a token. The ring shows partial fill.
- **Ready:** every input holds a token; the step can fire but has not yet started. For an agent step with no `person`, the step starts by itself once it is ready and an auto-run entry names it. For a step outside the auto-run list, it stays ready until fired by hand.
- **Working:** an agent step has taken its tokens and is running. Its tile shows activity; the step is not fireable again until it finishes.
- **Needs approval:** a person step that is ready. It waits for the person; no timer completes it.
- **Fired:** the step has completed and put tokens into its outputs. It returns to waiting once its inputs again hold tokens, or stays fired if it is a one-shot step and the run has not looped.

Place states:
- **Empty:** no tokens; label only.
- **Holding:** one or more tokens; the dots show the count.
- **Completed end place:** an end place that has received a token; shows the completion mark.

Run states:
- **Running:** auto-run entries are being processed.
- **Paused:** Pause has been activated. Tokens and steps freeze where they are; in-flight work does not complete until resumed. Pause label becomes Resume.
- **Idle:** nothing is ready to fire and no auto-run entry is pending. A run is idle when a step waits on a person or on an input that no step will produce.
- **Done:** every end place holds a token. With `loop` true, the run restarts after a short pause; with `loop` false, it stays done until Reset.

Transitions between these: a step turns ready when its last missing input receives a token; a step starts working when fired, by its auto-run entry or by the person; it fires (completes) when its work ends, which removes one token from each input and adds one to each output.

## Interactions
- **Pointer, step card:** opens the detail popover. Activating Fire or Approve inside it fires the step when it is ready; a step that is not ready shows a disabled action with the missing inputs named.
- **Pointer, Pause / Resume:** toggles the run's running state.
- **Pointer, Reset:** returns all places to their starting tokens and all steps to their starting states, and stops the run until started again.
- **Pointer, place:** shows the place's name and count in a title tooltip; no other action.
- **Keyboard, Tab:** moves through Pause, Reset, then each step card in canvas order (left to right, top to bottom). Places are not in the tab order.
- **Keyboard, Enter or Space on a step:** opens its detail popover, which receives focus.
- **Keyboard, Esc inside the popover:** closes it and returns focus to the step card.
- **Keyboard, Enter on Fire or Approve:** fires the step when it can fire.
- **Pointer press outside an open popover:** closes it.
- **Host changes to `places`, `transitions` or `auto_run`:** the net is rebuilt from the new definition and the run restarts.

## Motion (functional)
- While a step is working, a light travels along its incoming arcs and then its outgoing arcs in turn, repeating. The light is bright at the head and fades behind. The arc lines themselves stay grey.
- While a step is working, a soft highlight passes across its card; its name has a slow shimmer and its agent mark has a small twinkle.
- When a step completes, the light continues along its outgoing arcs and a token appears in each output place after the light reaches it, one after another.
- A person step that is waiting for approval shows a highlight across its card that is distinct from the working highlight and moves more slowly, and a gentle pulse on the person's photo. It uses no coloured fill or border; the state is carried by motion and the state word in the foot.
- Token movement from place to place is an animated slide. Tokens leaving an input and arriving at an output are not teleported.
- With reduced motion requested: no highlights, shimmer, twinkle or light travel. Tokens move from place to place directly (a jump, not a slide). Counters and state words update as normal.

## Accessibility
- Every step card is a button. Its accessible name includes the step name, the agent or person doing it, and the state word. Example shape: "Integrate, QA agent, waiting for inputs". The state is never conveyed by colour or motion alone.
- Every place has a title naming it and its token count, exposed to assistive tech.
- A polite live region announces, in words: which step has started working, which person is awaited, and which step has just fired. Token counts are announced when the run finishes or pauses, not on every token.
- Focus rings appear for keyboard focus only.
- Pause and Reset are named buttons. Pause changes its name to Resume while paused.
- The popover is a dialog labelled with the step name. Focus moves into it on open and returns to the step card on close.
- The net as a whole has a text alternative describing the run name and the counters, so a reader who cannot see the canvas still gets the summary.

## Responsive
- The net is drawn at its own natural size inside the card, then scaled down to fit the card's width. It is never scaled above its natural size.
- Below a minimum legible scale, the canvas scrolls sideways inside its own container. The page itself never scrolls sideways.
- Narrow widths: the run name takes its own row above the counters and controls.
- Light and dark themes follow the host: dark applies when an ancestor carries a dark-theme marker (a class or a data attribute).
- Phone width: step cards remain readable; the popover fills the width available.

## Composition hints
Card, circle diagram layer for places and arcs, tinted avatar tile, progress ring, state badge, popover or dialog, polite live region, button pair for run control, scaled-to-fit container.

## Acceptance checks
1. A step with two inputs, one holding a token and one empty, shows "1/2 inputs" and a partial ring; it does not fire.
2. When the second input receives a token, the step becomes ready; if it is an agent step in the auto-run list, it starts working on its own.
3. On completion, one token leaves each input and one token arrives in each output; a token count is conserved across the step.
4. A person step, once ready, shows the needs-approval state and does not complete until Approve is activated.
5. Pause freezes all tokens and working steps; Resume continues from the same point. Reset returns every place and step to its starting state.
6. With `loop` true, an end place receiving its token leads to a restart; with `loop` false, the run stays done until Reset.
7. Tab order visits Pause, Reset, then steps in canvas order; places are not focusable.
8. Enter on a step opens its popover with focus inside; Esc closes it and returns focus to the step card.
9. The popover lists every input with its token status and every output, and names the state word.
10. An agent step's accessible name contains its name, its agent name and its state word.
11. A polite announcement is made when a step starts working, when a person is awaited, and when a step fires.
12. With reduced motion requested, no continuous motion runs and tokens jump between places.
13. At phone width there is no horizontal page scroll; the canvas scrolls inside its own container only when scaled below legible size.
14. Changing `transitions` rebuilds the net and restarts the run.

## Amendment: structure and demo

Layout archetype: a left-to-right dependency graph of one run. Two starting places feed three parallel steps in the first band; their outputs join into a single review path; one end place marks the final state. A head row sits above the canvas.

Parts that must exist:
- Head: run name, tokens-in-flight counter, fired counter, Pause and Reset.
- Canvas grid: alternating place columns and step columns; a join step sits between two rows of inputs.
- Place circles with labels; the end place with its completion mark.
- Step cards with agent tile, step name, input count, ring and state word.
- Detail popover opened from any card.

Demo data (ours):
- Run name: "Launch 3.1".
- Places: "Schema ready" (starts with 2 tokens), "Client brief", "Copy approved", "Docs written" (starts with 0), "Tests green", "Live" (end place).
- Steps:
  - "Migrate schema", agent "Data agent", inputs: "Schema ready"; outputs: "Client brief".
  - "Update client", agent "Client agent", inputs: "Client brief"; outputs: "Tests green".
  - "Draft changelog", agent "Docs agent", inputs: "Schema ready"; outputs: "Docs written".
  - "Review copy", agent "Editor agent", inputs: "Docs written"; outputs: "Copy approved".
  - "Ship to live", person "Release lead", inputs: "Tests green", "Copy approved"; outputs: "Live".
- Starting token counts: 2 in "Schema ready" and none elsewhere, so "Migrate schema" and "Draft changelog" are ready at once.
- Auto-run: "Migrate schema", "Draft changelog", "Update client", "Review copy", then "Ship to live".
- `loop`: true.

Visible at rest in the gallery: head with the run name and counters; the five steps in mixed states (two ready, one working, one waiting for inputs, one needing approval); places holding tokens; the end place empty and unmarked; no popover open.

Acceptance checks (continued):
15. The gallery net shows six places and five steps with arcs connecting each step to its inputs and outputs.
16. "Ship to live" displays the needs-approval state and a person marker instead of an agent tile.
17. The head counters read the tokens in flight and "0/5 fired" at the start, and update as steps fire.
18. Opening "Ship to live" lists both inputs with their token status and its output "Live"; the Approve action is disabled until both inputs hold tokens.
19. The end place "Live" shows its completion mark only after a token arrives there.
