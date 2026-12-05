# Print-shop object study

![Thirteen print-shop objects in brushed metal, purple and paper](study.png)

Original ImageGen raster, 1254 × 1254 px. SHA-256 `8fcb75d862591db9f5a3ce51f29b591617919774b7528f980b6e6f96d2f12d30`. The sheet contains no editable geometry. Keep it out of the public build. Read left to right by row.

1. Button, TextField, UnitField, Meter
2. Heading, Text, Callout, Stamp
3. Card, Column, Grid, StatStrip
4. ResultPanel, centered

## Delivery size probe

On 5 December 2026, cwebp 1.6.0 encoded each 298 × 298 px region to a square WebP at quality 84. Coordinates are pixels from the upper left. The encoder reported the byte counts below. This probe discarded the output and did not measure browser loading or decoding.

```sh
cwebp -short -q 84 -crop "$x" "$y" 298 298 -resize "$n" "$n" study.png -o /dev/null
```

| Catalog name | x | y | 144 px bytes | 288 px bytes |
|---|---:|---:|---:|---:|
| Button | 12 | 44 | 1804 | 4060 |
| TextField | 324 | 44 | 1200 | 2944 |
| UnitField | 628 | 44 | 1836 | 4348 |
| Meter | 942 | 44 | 2510 | 5682 |
| Heading | 12 | 344 | 1814 | 4036 |
| Text | 324 | 344 | 2178 | 5114 |
| Callout | 628 | 344 | 1432 | 3136 |
| Stamp | 942 | 344 | 1882 | 4034 |
| Card | 12 | 640 | 1242 | 2832 |
| Column | 324 | 640 | 2196 | 5166 |
| Grid | 628 | 640 | 2532 | 6136 |
| StatStrip | 942 | 640 | 2192 | 5132 |
| ResultPanel | 468 | 934 | 2358 | 5288 |

## Generation prompt

```text
Create a square precision industrial design contact sheet for a component collection. Exactly THIRTEEN individual miniature product renders on one seamless pearl-grey studio background. Three rows of FOUR objects each. Bottom fourth row has only ONE object, centered horizontally. Keep four uniformly spaced row centers, at 12.5%, 37.5%, 62.5%, 87.5% of the page. First three rows have column centers at 12.5%, 37.5%, 62.5%, 87.5%. Allow ample blank space around every product, each takes less than 19% of total sheet width and height including shadow for individual square crops. No grid lines, no captions, no frames, no UI. Consistent orthographic three-quarter camera slightly above looking from the front-right. Swiss physical desk instruments, photorealistic PBR, brushed aluminium with hairline highlights and chamfered edges, porcelain ivory inserts, saturated deep violet enamel active parts, graphite recesses. Soft short contact shadows, broad overhead softbox. Clean chunky geometries, readable small, attractive and tactile like Braun product photography. Every device is unique and demonstrates one function, no clutter, no text except the specified embossed H.

Objects in strict reading order, left to right.
Top row:
1. Button. One single fat round violet pushbutton seated in a satin aluminium square desktop switch housing.
2. Text field. A wide recessed ivory writing slot in a steel frame with one raised thin upright violet insertion cursor on the left.
3. Unit field. A short physical precision caliper with graduated ivory ruler and sliding purple measuring jaw.
4. Meter. A half-round ivory analog gauge in a brushed metal casing with ticks, a violet arc and a graphite needle.
Second row:
5. Heading. A singular upright violet letter H, oversized letterpress type on a short brushed metal foot.
6. Text. A slightly tilted ivory letterpress proof slotted into a metal holder. Five graphite grooves of varying length form a paragraph with one violet underline. No letters.
7. Callout. A little folded ivory attention placard displaying a relief violet exclamation point attached to a short silver side clip.
8. Stamp. A physical hand stamp with violet turned handle, metal shoe and one small violet check impression on a sheet below.
Third row:
9. Card. A single heavy ivory index card with a violet corner tab, fitted in a shallow open aluminium tray.
10. Column. Three distinct horizontal file trays stacked vertically with a violet spacer between each. Seen from the side at three-quarter angle.
11. Grid. A square machined metal parts tray divided into nine equal compartments in a three-by-three matrix, one filled violet insert.
12. Stat strip. A horizontal bank of exactly three little mechanical counters, ivory rotary drums detailed with violet ticks, aligned in a slim steel housing.
Fourth row centered:
13. Result panel. A miniature desktop receipt printer in brushed aluminium, violet feed roller, issuing a curved ivory slip with a bold raised violet check mark on it. Same scale as the other twelve.

No extras in the bottom row. No typographic labels, numbers, words, watermarks, logos, gradients, glowing effects, generic cubes, floating elements or charts. Each of the thirteen products isolated and fully inside its own crop area.
```
