# Tidal Wash Backdrop

Source item: affectUI Pro `motion/lagoon-gradient` (functional reference only; see README).

## Purpose
An animated colour field that sits behind content and fills its container. Colour is spread evenly across the surface and fades toward a paper-coloured top edge, so text placed in the upper part keeps full contrast. Used behind hero sections, case-study cards and call-to-action blocks, and behind a headline or short quote. Not for long body text, and not for many instances on one screen.

## Data
| Field | Type | Meaning |
|---|---|---|
| `children` | node, optional | Content drawn above the field. Announced to assistive tech; the field itself is not. |
| `palette` | five colours, optional | Ordered: paper, light, mid, deep, accent. Paper must match the surface behind the component. Defaults to the system palette for the active theme. |
| `cycle_seconds` | number, default: the system loop length | Length of one loop. `0` renders a still frame. |
| `fade` | number 0 to 1, default 1 | How far the colour recedes into paper toward the top edge. `0` keeps colour to the top. |
| `strength` | number 0 to 1, default 0.75 | How saturated the colour is. |
| `class_name` | string, optional | Extra class on the root, for height or corner rounding. |
| `style` | style object, optional | Inline styles on the root. |

Theme: the field has its own light and dark palette. When `palette` is supplied it applies to both themes unless the host overrides per theme.

## Anatomy
1. Root: a region that fills its container. It has no intrinsic height; the host must give it one.
2. Field: a full-bleed surface painted behind everything else, softened by a blur that scales with the root's width.
3. Fade band: the top portion of the field, blended toward paper colour according to `fade`.
4. Content layer: `children`, layered above the field, unaffected by it.

## States
- **Playing:** the field moves continuously on its loop while visible.
- **Paused, off screen:** the field stops drawing when the root leaves the viewport and resumes when it returns.
- **Still:** `cycle_seconds` of `0`, or reduced-motion preference set. The field shows one fixed frame; the frame is still a full field, not a blank.
- **Unsupported:** when the host cannot draw the field, a flat paper-to-palette fallback fills the root. Content is unaffected.
- **Unmounted:** the field releases its drawing context and stops all work.

Changing `palette`, `fade` or `strength` updates the field without restarting the loop. Changing `cycle_seconds` takes effect from the current position in the loop.

## Interactions
None. The field is decorative and does not take pointer or keyboard input. Pointer and keyboard events reach `children` unchanged, and the root never captures them.

## Motion (functional)
- The colour is an organic field of soft, overlapping bands. The bands move slowly and their centre of motion drifts.
- Every movement runs on a closed orbit: one loop ends exactly where it began, so the loop has no seam and the field never drifts into an uneven corner.
- A regulator watches how much colour is present and how it splits between left and right, and pulls the field back toward its average over the loop. Colour never collects in one corner for long.
- Frame rate is capped at a modest rate; the softness of the blur hides the lower rate.
- Reduced motion or zero cycle: one still frame, no loop.

## Accessibility
- The field and its fallback are hidden from assistive tech. Only `children` are announced.
- Text placed over the field must sit in the faded upper part, where the paper colour gives it full contrast. Text over the coloured lower area does not meet contrast on its own; put it on a card in that case.
- The field carries no information, so no state is conveyed by colour alone.

## Responsive
- Fills its container in both directions. The root needs an explicit height from its host or class; without one it collapses.
- The blur radius grows with width, so the look stays proportionate from phone to desktop.
- At phone width the field never causes horizontal page scroll; the root clips to its own box.
- Corner rounding and extra spacing come from `class_name` or `style`, not from the field.

## Performance
- The field is painted at a fraction of its displayed size and upscaled with blur. The visual result is equivalent at the displayed size.
- Pauses when off screen and releases its drawing context on unmount.
- Each instance owns one drawing surface. Several on one screen multiply the cost; the component's guidance is one or two per view.

## Composition hints
Container element with a fixed or responsive height, a full-bleed canvas or graphics surface, an intersection observer for pause, a reduced-motion preference check, a blur layer, and a children slot layered above.

## Acceptance checks
1. With `cycle_seconds` greater than 0 and the field visible, successive frames differ; the loop repeats without a visible seam at the wrap point.
2. With `cycle_seconds` of 0, the field shows one identical frame over time.
3. With reduced motion requested, the field shows a still frame and does not animate.
4. Scrolling the root out of the viewport stops drawing work; scrolling it back resumes the loop.
5. Unmounting the component releases its drawing surface; no loop keeps running afterwards.
6. Children render above the field and receive pointer and keyboard input unchanged.
7. With `fade` at 1, the top edge of the field is visibly paper-coloured; with `fade` at 0, colour reaches the top edge.
8. Changing `palette` recolours the field without remounting the component.
9. Screen readers announce only `children`.
10. On a phone-width viewport the page has no horizontal overflow from the field.

## Amendment: structure and demo

**Archetype: a hero backdrop.** One wide panel with the field filling it, and a short block of content placed in the faded upper part.

**Parts that must exist**
- Panel: the field fills the whole panel.
- Upper content: a headline and one line of supporting text in the faded top third.
- Theme control above the panel that switches between light and dark palettes for the demo only.

**Gallery demo (our own wording and values)**
- Light theme: pale paper top, mid-tone colour through the lower half.
- Dark theme: dark paper top, deep colour through the lower half.
- Two extra examples below the main panel, each labelled: "Custom palette" with a warm five-colour set, and "Slow loop" with a longer cycle and colour reaching the top edge.

**Visible at rest**
- Main panel showing the field in the selected theme, playing.
- Headline sitting in the faded upper area with full contrast.
- Theme control with light selected.
- Two example panels, marked as examples; their content is not required to be interactive.

**Acceptance checks (continued)**
11. The main panel fills its container edge to edge with no visible gap at the sides or bottom.
12. Switching the theme control changes the field's palette from light to dark without a page reload.
13. The headline stays legible over the upper fade in both themes.
14. The "Slow loop" example shows colour touching the top edge; the main panel does not.
15. The examples stack under the main panel at phone width, with no horizontal scroll.
