# Agent Handover Scene

Source item: affectUI Pro `illustrations/agent-mode` (functional reference only; see README).

## Purpose
A decorative product scene showing the moment a chat composer switches from asking a question to handing over a task. A pointer travels to a mode pill, the pill turns on, and the field's placeholder changes from a question prompt to a task prompt. Used in feature sections, launch posts, bento grids, hero sides and still images where a reader should understand "this is where you hand the agent work" at a glance. It is an illustration, not a control.

## Data
| Field | Type | Meaning |
|---|---|---|
| `placeholder` | string | Placeholder text while agent mode is off. Default: a generic question prompt. |
| `agent_placeholder` | string | Placeholder text once agent mode is on. Default: an instruction to hand a task over. |
| `mode_label` | string | Text on the mode pill. Default: the word "Agent". |
| `agent_id` | string | Identity of the agent. Drives a small deterministic mark beside the pill, so the same id always draws the same mark and different ids draw different marks. Default: a neutral id. |
| `active` | boolean, optional | Holds the mode on (true) or off (false). When omitted, the scene follows the pointer. |
| `class_name` | string, optional | Extra class on the root element. |

## Anatomy
In reading order, inside one card centred in the box:
1. Field line: the placeholder text, leading edge.
2. Tool row beneath the field, leading to trailing: an add control, an attach control, the mode pill, a voice control. Only the mode pill is meaningful in the scene; the others are decorative glyphs.
3. Mode pill: the label, with the agent mark at its leading side. Carries an off appearance and an on appearance.
4. Pointer: a cursor shape resting below and to the trailing side of the pill, outside the card's text.
5. Backdrop: a soft gradient that fills the whole box and sits behind the card, so the scene needs no outer background.

## States
- **Off, at rest:** placeholder shows the question prompt; pill is quiet with muted label; no pointer over it.
- **Hovered or active (on):** pill shows the active appearance; the mark is lit; placeholder shows the task prompt; the pointer rests on the pill.
- **Leaving:** pointer returns to rest; pill returns to off; placeholder returns to the question prompt.
- **Held (`active` set):** the scene stays in the chosen state regardless of the pointer. Used for stills and social images.
- **Reduced motion:** same two states, reached without any travelling or blur.
- **Dark mode:** the card, pill, text and backdrop all switch palette together. Follows an ancestor with a dark theme marker.

## Interactions
This scene has no operable controls. It is hidden from assistive technology and holds no focusable element.
- **Pointer enters the scene box:** triggers the on sequence, unless `active` is set.
- **Pointer leaves the scene box:** triggers the return sequence, unless `active` is set.
- **Touch-only contexts:** no pointer is present, so the scene stays off unless `active` is set. Hosts that want it on for touch must pass `active`.
- **Keyboard:** no focus stop, no key handling.

## Motion (functional)
- On enter: the pointer travels in a straight line from its rest position onto the pill. On landing, the pill compresses briefly, then settles into the active appearance; the mark plays a single small attention animation; the placeholder crossfades to the task prompt with a soft-focus blur.
- On leave: the pointer travels back to rest; the pill and placeholder revert in the reverse order.
- Continuous: the backdrop gradient drifts very slowly and loops. The drift never stops during hover changes.
- Reduced motion: the pointer and the pill change state without gliding; the gradient and any caret hold still.
- When `active` is set, the scene shows the held state immediately with no transition on mount.

## Accessibility
- The whole scene is decorative: it is excluded from the accessibility tree, and its placeholder text is not announced.
- Nothing in the scene is focusable, so keyboard users are not presented with a control that does nothing.
- Any surrounding copy that explains the feature must carry the meaning; the scene adds no information only available visually.
- Motion obeys reduced-motion preferences as described above.

## Responsive
- Fills its containing box, with a minimum size of a phone-width card. Below that minimum, the scene is clipped rather than reflowed.
- The card is always wider than the box, so the trailing edge is cut at any size. The scene is scaled as a whole for small screens rather than rearranging its parts.
- Long placeholder text: the field width is a settable value; set it to the width of the longest placeholder so the content stays centred.
- The page never scrolls sideways because of the scene; the scene contains its own overflow.

## Composition hints
Card surface, text field line, pill toggle that is not a focus stop, small icon set, pointer overlay, deterministic glyph generator keyed by id, gradient backdrop, reduced-motion preference check, theme-aware tokens. No interactive composer parts are needed.

## Acceptance checks
1. With `active` true, the pill renders in the active appearance and the placeholder shows the task prompt on first paint.
2. With `active` false, the pill renders in the off appearance and the placeholder shows the question prompt, regardless of pointer position.
3. With `active` omitted, entering the box moves the pointer onto the pill and switches the pill and placeholder to the on state; leaving the box reverts them.
4. The scene has no element in the tab order and is excluded from the accessibility tree.
5. Two different `agent_id` values produce visibly different marks; the same id produces the same mark across renders.
6. Under reduced motion, the on and off transitions complete without intermediate pointer positions.
7. A custom `agent_placeholder` longer than the default is shown in full on one line within the card's width, once the width setting is adjusted.
8. Dark theme marker on an ancestor switches the card, pill, text and backdrop to the dark palette without a reload.
9. At phone width the page has no horizontal overflow caused by the scene.

## Amendment: structure and demo

Layout archetype: a single centred card on a gradient backdrop, filling a box at least as large as a phone-width card.

Parts that must exist:
- Backdrop filling the whole box, drifting slowly.
- Card containing the field line and the tool row.
- Mode pill at the tool row's trailing third, with the agent mark at its leading side.
- Pointer overlay positioned from its rest point to the pill.

Demo (gallery, our own wording):
- Placeholder off: "Ask the assistant anything about your data".
- Placeholder on: "Give the assistant a task to run in the background".
- Pill label: "Agent".
- Agent id: a neutral example id such as "agent".

Visible at rest in the gallery: pointer hovering the scene, so the pill is in the on state and the placeholder shows the task prompt. A second held example shows the on state with no pointer.

Acceptance checks (continued):
10. The gallery card is centred in its box at desktop width, with the backdrop filling the box edge to edge.
11. The pill sits to the trailing side of the tool row and carries the label "Agent".
12. The held example shows the on state with no pointer overlay movement during a still capture.
13. No text inside the scene is selectable or announced.
