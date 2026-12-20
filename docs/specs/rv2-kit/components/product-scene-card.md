# Product Scene Card

Source item: original to rv2, no affectUI counterpart.

## Purpose
One entry in a product portfolio: a framed 3D scene that pictures the product, the audience it serves, its name, its promise, how far along it is and its links. A grid shows the portfolio two entries to a row. Used on company and portfolio pages that must read well with no script running.

## Data
| Field | Type | Meaning |
|---|---|---|
| `name` | string | Product name, rendered as the card's heading. |
| `promise` | string | One sentence on what the product does for its audience. |
| `scene` | scene art, optional | An image, or one tile of an even grid of tiles in one image, named by column and row from zero. |
| `scene_label` | string, optional | What the scene shows, for assistive technology. Without it the scene is decorative. |
| `audience` | string, optional | Who the product is for, above the name. |
| `status` | availability and words, optional | Live, pilot, in review or in development, with the words the host shows for it. |
| `primary` | link, optional | The main way in, usually the product itself. |
| `secondary` | links | Further links, such as a guide or a worked example. |
| `footnote` | string, optional | Small print under the links, such as who made it. |
| `heading` | level | Heading level of the name, second or third. Defaults to third. |

A link carries its label, its address and whether it leaves the site.

## Anatomy
In reading order:
1. Scene, centred, square, in a soft frame.
2. Meta: audience, then the availability label on its own line, so the label sits in the same place on every card in a grid.
3. Name.
4. Promise.
5. Links row: primary first, then secondary links.
6. Footnote.

## States
- **At rest:** flat card, scene upright.
- **Hover or focus within:** the card rises slightly and its shadow deepens; the scene leans back a little and the art grows a touch.
- **No scene:** the card starts with the meta row.
- **No links:** the links row is omitted.

## Interactions
- **Pointer or keyboard on a link:** follows it. An external link opens a new tab without giving the new page a handle on this one.
- **Tab:** moves through the links in order; the card itself is not focusable.

## Motion (functional)
- The rise and lean need no script, so they work on statically served pages with scripts removed.
- Reduced motion: no rise, no lean, no growth; the shadow still deepens.

## Accessibility
- The name is a real heading at the chosen level.
- A labelled scene is one image with that label; an unlabelled scene is hidden from assistive technology.
- Availability is text, not colour alone.
- Link targets are at least 44 pixels tall.

## Responsive
- Two cards per row when the grid is wide enough, one when it is narrow. The grid's own width decides, not the screen's, so a grid in a sidebar or a narrow preview stacks too. Never more than two.
- The scene keeps its square shape and caps its width; text wraps.

## Acceptance checks
1. A scene tile at column 2, row 1 of a 4 by 4 grid shows only that tile.
2. A tile outside the grid shows the last column or row instead of empty space.
3. With a scene label the scene is one labelled image; without one it is hidden from assistive technology.
4. An external link carries a new-tab target and `noopener noreferrer`; an internal link carries neither.
5. The heading level follows `heading`.
6. Hover lifts the card and leans the scene with no script on the page; reduced motion keeps both still.
7. Two cards share a row in a wide grid and stack in a grid about 390 pixels wide, on any screen.
