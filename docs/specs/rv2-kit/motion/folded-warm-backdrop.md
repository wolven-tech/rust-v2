# Folded Backdrop

Source item: affectUI Pro `motion/apricot-gradient` (functional reference only; see README).

## Purpose
A living, low-contrast backdrop that sits behind a headline, a short quote or a call to action. It is a field of soft, folded bands of colour that drift slowly and never resolve into a pattern the eye can lock onto. Its job is to make a surface feel alive without competing with the text on it. It is decorative: nothing in it carries information.

## Data
| Field | Type | Meaning |
|---|---|---|
| `children` | ReactNode, optional | Content rendered above the backdrop. Text placed here sits in the faded upper region. |
| `colors` | five colour roles, optional | Ordered roles: paper, light, mid, deep, accent. Paper must match the surface behind the component so the top edge disappears into it. Missing roles fall back to the built-in palette. |
| `speed` | number, optional | Length of one full loop in seconds. Zero freezes the field on a single still frame. |
| `fade` | number, optional, 0 to 1 | How far the colour dissolves into the paper colour toward the top edge. 0 keeps colour to the top; 1 fades it out early. |
| `intensity` | number, optional, 0 to 1 | How strongly the colour shows. 0 shows only the paper colour; 1 shows full colour. |
| `className` | string, optional | Extra class on the root, for example to set its height or rounded corners. |
| `style` | style object, optional | Inline styles on the root. |

Colour roles are the only visual parameters the host sets. Shape, motion and layering are fixed by the component.

## Anatomy
In stacking order, back to front:
1. Root: fills its container. Its size is set by the host, not by the component.
2. Paper layer: the flat base colour. Visible wherever no colour band reaches.
3. Colour field: the folded bands, drawn live and softened so no edge reads as sharp.
4. Fade band: a gradient from the colour field into the paper colour, strongest at the top edge.
5. Children layer: whatever the host places, above everything else.

There is no visible border, shadow or control on the component itself.

## States
- **Animated:** the field moves continuously on a closed loop. Each loop returns exactly to its starting frame, so the field never drifts away from its start over time.
- **Still:** `speed` is zero, or reduced motion is requested. The field shows one frame and does not change.
- **Off screen:** the field stops moving while the component is outside the viewport and resumes when it re-enters. The frame it resumes from is the one it would have shown had it never stopped.
- **Unmounted:** the drawing resources are released. Remounting starts the field from its first frame.
- **Fallback:** where live drawing is not available, the host sees the paper colour and the children; no broken state is shown and the children stay fully readable.
- **Light and dark:** the colour roles are the host's choice per theme. The component does not switch them itself.

Transitions: changing `colors` recolours the field over the same loop; it does not restart the loop. Changing `intensity` or `fade` takes effect without a jump. Changing `speed` between non-zero values changes the pace without a jump in position.

## Interactions
- The component has no pointer or keyboard behaviour of its own. Pointer events pass through to whatever the host places in `children`.
- The backdrop never takes focus and is never in the tab order.
- Text selection inside `children` works normally.

## Motion (functional)
- The bands are shaped from smooth, organic, non-repeating variation. They turn slowly around a centre that itself drifts.
- Every movement lies on a closed orbit, so the loop is seamless.
- A small regulator measures how much colour is showing, and how it is balanced between the left and right halves, and evens it out over time. The result is that colour stays spread across the field instead of pooling in one corner.
- Motion is slow enough that no single band reads as moving quickly; the perceived change over a few seconds is a gentle reshaping.
- With reduced motion requested, the field shows its still frame and the regulator does not run.

## Accessibility
- The field and its fallback are hidden from assistive technology. Only `children` are announced.
- Contrast is designed around the fade: the upper part of the component is close to the paper colour, which is where text should sit. Text placed in the coloured lower region loses contrast as the colour strengthens.
- No content in the backdrop conveys meaning, so nothing is lost when it is still or hidden.
- Reduced motion is honoured without a setting from the host.

## Responsive
- Fills whatever width and height the container gives it. The host must give the root a height; without one it has no visible area.
- The softness scales with width: wider containers show larger, softer bands, so the look stays proportional rather than becoming busier.
- Works at phone width without horizontal overflow; the component never adds its own scrollbars.
- Corner rounding and borders come from the host through `className` or `style`.

## Performance
- The field is drawn at a reduced resolution and softened on display, so the cost is roughly independent of the container's real pixel size.
- Frame rate is capped well below the display rate; the softening hides the lower resolution and rate.
- Drawing pauses when the component is off screen, so several instances below the fold cost nothing until they are visible.
- Each instance holds its own drawing context. The docs say to use few of them on one screen; a page with many instances becomes costly. Prefer one backdrop per surface.
- On unmount, drawing resources are released; a page that mounts and unmounts many instances must not leak them.

## Composition hints
Root container, a drawing surface for live shading, a layer for the fade, a children slot, a reduced-motion check, a viewport-visibility check, a theme-aware colour set.

## Acceptance checks
1. Mounting the component with no props shows the paper colour and colour bands, animated, with no children.
2. Children render above the backdrop and remain selectable and focusable as the host intends.
3. The backdrop has no focusable element and no entry in the tab order.
4. With `speed` zero, two captures taken at later moments show the same frame.
5. With reduced motion requested, the component shows a still frame and no regulator activity is visible over time.
6. Scrolling the component out of view stops its movement; scrolling it back resumes it without a jump.
7. Changing `colors` at runtime changes the colour of the bands without restarting the loop position.
8. Setting `intensity` to 0 shows only the paper colour; setting it to 1 shows full colour bands.
9. Setting `fade` higher pushes colour away from the top edge; text placed in the top third remains readable against the paper colour.
10. A container with no height shows nothing and does not collapse the page.
11. Unmounting the component releases its drawing resources; mounting it again starts from the first frame.
12. At phone width there is no horizontal page overflow and the bands fill the container.
13. Where live drawing is unavailable, the children render over a flat paper-coloured surface and remain fully readable.
