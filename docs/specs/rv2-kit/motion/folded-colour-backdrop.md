# Folded Colour Backdrop

Source item: affectUI Pro `motion/iris-gradient` (functional reference only; see README).

## Purpose
A full-bleed, slowly living colour field placed behind a block of content: a hero, a case-study card, or a call-to-action panel. The field is soft and folded rather than a plain gradient, and it keeps its colour spread evenly across the whole area as it moves, so no corner goes bare or saturated. Content sits on top of it and stays readable because the field fades toward the page's base colour near the top.

## Data
| Field | Type | Meaning |
|---|---|---|
| `children` | node, optional | Content rendered above the field. |
| `palette` | five colour values, in order: paper, light, mid, deep, accent | Paper is the base colour and must match the surface the block sits on. Light, mid and deep are the field's tones from lightest to darkest. Accent is a small, brighter highlight that appears within the field. |
| `dark_palette` | five colour values, optional | Used instead of `palette` when the theme is dark. When omitted, the dark theme uses the design system's dark variant of the same roles. |
| `speed` | number, default slow | Seconds for one full loop. Zero means a still frame. |
| `fade` | number 0 to 1, default 1 | How far the field fades into paper toward the top edge. 0 keeps the field's colour up to the top edge; 1 fades it fully to paper there. |
| `intensity` | number 0 to 1, default 0.75 | Strength of the colour against paper. 0 is near-paper; 1 is full colour. |
| `class_name`, `style` | optional | Extra styling on the root, for example height or corner radius. |

## Anatomy
In reading order, from back to front:
1. Paper base: the surface colour filling the root.
2. Field: the folded colour bands, drawn live, covering the root.
3. Fade layer: the top portion of the field is blended toward paper according to `fade`.
4. Children: the caller's content, above everything else, with normal layout and focus behaviour.

The root has no intrinsic size. It fills whatever container it is given.

## States
- **Live:** the field is animating, on screen, and `speed` is greater than zero.
- **Paused off-screen:** the root is outside the viewport; animation stops and the last frame stays in place until it returns.
- **Still:** `speed` is zero, or reduced motion is preferred; the field shows one fixed frame of the same composition.
- **Fallback:** the environment cannot draw the live field; a static field of the same palette and fade is shown. No animation runs.
- **Unmounted:** the live drawing resources are released; nothing remains running.
- **Light and dark theme:** the same composition under the active palette. The field recolours without restarting its loop.

Transitions: changing `palette` or `fade` changes the colours on the next frame and keeps the current position of the loop. Changing `speed` to zero freezes the current frame; changing it back from zero resumes from that frame.

## Interactions
- **Pointer:** no effect on the field. Pointer events reach the children as normal.
- **Keyboard:** the field takes no focus. Focusable children keep their normal order and focus rings.
- **Text selection:** the field is not selectable; selection within children works normally.

## Motion (functional)
- The field is a soft, folded composition of bands rather than blobs. The band shapes are generated procedurally, not drawn from a fixed image.
- The bands turn slowly around a centre that drifts across the field.
- Every movement is on a closed orbit. One loop ends exactly where it began, so the animation repeats without a visible jump, and the centre never wanders into a corner or leaves the field.
- A regulator runs continuously. It measures how much of the colour shows across the field and how that colour is split between the left and right halves, then nudges the field back toward an even spread over the loop's average. The result is that the colour stays evenly distributed for the whole loop and does not drift into one side.
- Accent highlights follow the same loop and do not pulse independently.
- Reduced motion, or `speed` of zero, shows the still frame and nothing moves.

## Accessibility
- The field is decorative. It is hidden from assistive technology; only `children` is exposed.
- Text placed over the field should sit in the faded upper part, where the paper colour gives the strongest contrast. Text over the mid-depth lower part relies on the caller's choice of palette.
- Content must meet its own contrast requirement against the paper colour where it sits. The field does not guarantee contrast for text placed over its deeper tones.
- No flashing and no rapid change in luminance occur. The motion is slow and continuous.
- Reduced motion is honoured: the field shows one still frame.

## Responsive
- Fills its container in both directions. The caller gives the root a height; with no height the container's own size applies.
- The softness of the bands scales with the width of the root, so a wide hero and a narrow card show the same visual character rather than a sharper or blurrier version.
- At phone width the field keeps its composition and fills the block; children reflow normally.
- Resizing redraws the field at the new size without restarting the loop.

## Performance
- The field is computed at a reduced resolution and scaled up with softening, so fine detail is never needed.
- It is redrawn at a capped frame rate; the softening hides the lower rate.
- Animation pauses as soon as the root leaves the viewport, and resumes on return.
- Drawing resources are released when the component unmounts.
- Several fields on one screen each run their own drawing loop. The spec's guidance is one field per screen region; many fields on one screen is a known cost, not a supported layout for the source item.

## Composition hints
- Container block with a configurable height.
- Off-screen visibility observer to pause the loop.
- Offscreen or GPU drawing surface for the field, with a CPU-drawn static fallback.
- Two-layer blend for the fade into paper.
- Reduced-motion media query.
- Palette and dark-theme token set, five roles each.

## Acceptance checks
1. With five palette values supplied, the field uses all five roles and the paper colour is the base of the root.
2. With `fade` at 1, the top edge of the field matches the paper colour; with `fade` at 0, the field's colour reaches the top edge.
3. With `speed` at zero, two captures taken at different times show the same frame.
4. With reduced motion preferred, the field shows a still frame and nothing moves.
5. Scrolling the root out of the viewport stops the animation; scrolling it back resumes it.
6. Removing the component releases its drawing resources; no loop continues.
7. Children render above the field, are read by assistive technology, and the field itself is not announced.
8. The field fills a container of any width and height given to it, and the band softness looks the same at a narrow and a wide width.
9. At phone width the block fills its container, nothing scrolls sideways, and children reflow normally.
10. Switching the theme to dark applies the dark palette, or the dark variant when none is supplied, without restarting the loop.
11. If live drawing is unavailable, the static fallback shows the same palette and fade and nothing animates.
12. The colour stays evenly spread across the field over one full loop; no corner is left empty for a sustained period.

## Amendment: structure and demo

Archetype: a hero block with a headline and short line, set on a full-bleed field, with a small call to action beneath. A second, smaller example sits below it in its own labelled group.

Visible at rest:
- Hero block at roughly full width of the gallery frame, with the field filling it, content centred near the top half.
- Headline and short line in the upper, faded part of the field. Text is plain, not gradient-filled.
- One call-to-action control beneath the text.
- Example group below: a second field in a narrower card, with a short caption and no call to action.

Demo data (ours):
- Hero headline: "Plan the next release with fewer surprises."
- Hero supporting line: "A short summary of what is changing and why it matters."
- Call-to-action: "See the plan".
- Card caption: "Slower field with colour reaching the top edge."
- Palette for the hero: a paper tone matching the gallery surface, three tones of one hue family, and one brighter accent. The dark theme uses a darker set of the same roles.
- Hero: default `fade`. Card: `fade` set low so colour reaches the top edge, and `speed` set slower than the hero's.

Motion at rest: the hero field is live and looping; the card field is live and looping at its slower speed.

Acceptance checks (continued):
13. The hero block fills the gallery frame and its headline sits in the upper, faded part of the field.
14. The headline is plain text with no gradient fill, and the call-to-action sits beneath it.
15. The card example has a visible caption and its colour reaches the top edge, unlike the hero.
16. In the gallery, both fields animate; the card loops more slowly than the hero.
17. The gallery shows no placeholder and no fallback state at rest when live drawing is available.
