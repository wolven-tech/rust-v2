# Regional Visibility Map

Source item: affectUI Pro `screens/brand-regions` (functional reference only; see README).

## Purpose
A full analytics screen that answers one question for a brand: in which countries does it show up in AI-generated answers, how strongly, and how is that changing. A world map shaded by a chosen measure sits beside a ranked list of the same countries, so a person can read the pattern at a glance and then check exact figures row by row. The screen is one tab of a wider brand-insights view; the other tabs are navigated away from through a callback.

## Data
| Field | Type | Meaning |
|---|---|---|
| `region_rows` | list of Region | Every country with data. Countries absent from the list render as no-data. |
| `heading` | string | Page title, shown in the top bar. |
| `answer_count` | number | How many answers the figures are drawn from. Shown on a button beside the tabs. |
| `reading_date` | date | Last day of the selected period. Shown in the map tooltip. |
| `default_tab` | enum | Tab the screen opens on. One of the seven brand-insight tabs; this screen is the Regions tab. |
| `workspace_name` | string | Shown in the sidebar header. |
| `on_tab_change` | (tab) => void | Called when another tab is chosen. The host routes to that page. |
| `on_navigate` | (label) => void | Called with the label of a sidebar item. |
| `on_answers` | () => void | Called when the answer-count button is activated. |
| `is_loading` | boolean | Shows the neutral placeholder map and placeholder rows. |
| `is_empty` | boolean | Shows the empty map and the empty-list note. |
| `root_hook` | string, optional | Extra host-supplied hook on the root element. |

Region:

| Field | Type | Meaning |
|---|---|---|
| `region_id` | string | ISO 3166 numeric code. Used to find the country on the map. |
| `name` | string | Display name. |
| `flag` | string, optional | Short mark shown before the name. |
| `visibility` | number | Share of answers that mention the brand, as a percentage. |
| `share_of_voice` | number | Share of brand mentions among all brands named in the same answers, as a percentage. |
| `sentiment` | number | Score of how the mentions read, on the host's scale. |
| `change` | { visibility, share_of_voice, sentiment } | Movement of each measure against the period before. Signed percentage points. |

Sign convention: a positive change is an increase; the list and map show the sign explicitly.

## Anatomy
In reading order, inside the screen's own frame (the shared workspace shell provides the sidebar):
1. Top bar: the page heading, the row of brand-insight tabs, a "More" menu for tabs that do not fit, and the answer-count button.
2. Control row: a period selector (7 days, 15 days, 30 days, custom), then filter buttons for tags, topics and platforms.
3. Regions panel, which holds:
   - a chart-config button at its top corner,
   - the world map,
   - a legend beside the map: a low label at the scale's start and the highest value in the set at its end,
   - a measure selector: visibility, share of voice, sentiment,
   - the ranked list.
4. Explanatory sections below the demo: "When to use", "When not to use", installation, usage, API reference, keyboard interactions, accessibility, motion, responsive behaviour and related screens. These are documentation, not part of the screen's runtime.

The ranked list has one row per region: flag and name, the chosen measure's value, and the change against the prior period.

## States
- **Sample data:** the default. Map and list populated; the top-ranked regions are the most intensely shaded on the map.
- **Loading:** the map shows as a uniform neutral shape with a looping tone pulse; the list shows placeholder rows. The regions panel is busy.
- **Empty:** the map stays neutral with a short note that no answers exist yet; the list shows the same note in place of rows.
- **Region selected through the list:** the row and its country on the map are both highlighted.
- **Region hovered on the map:** the country and its list row light up together, and a card with the region's figures appears over the map. Other countries fade slightly.
- **Measure changed:** the map recolours and the list re-sorts by the new measure. The legend's end value updates.
- **Zoomed:** the map shows the chosen part of the world (the Americas, Europe, Asia or the whole world). The zoom resets to the whole world when the same action is repeated on the map.
- **Shading off:** the chart-config menu can turn off value shading; countries then share one tone, with data present or absent shown by a small marker only.
- **Layout narrow:** the regions panel stacks; the list sits beneath the map.
- **Dark theme:** the screen follows the dark theme of an ancestor element.

Transitions: a country's card fades in and out with hover; a measure change cross-fades the map tones; state switches between loading, empty and sample happen at once with no intermediate frame.

## Interactions
- **Pointer, tab:** calls `on_tab_change` with that tab. The active tab is shown and announced as selected.
- **Pointer, More:** opens a menu with the tabs that do not fit in the bar.
- **Pointer, period:** changes the period; the custom option opens a date range.
- **Pointer, measure:** switches the measure shown on the map and in the list.
- **Pointer, country on map:** highlights it, shows its card; a second press on the same country does not change selection.
- **Pointer, list row:** highlights the row and its country; pressing it again clears the selection.
- **Pointer, chart config:** opens a menu with zoom presets (whole world, Americas, Europe, Asia) and a toggle for value shading.
- **Pointer, answers button:** calls `on_answers`.
- **Pointer, filter buttons:** open menus for tags, topics and platforms.
- **Keyboard, Tab:** from the top bar into the regions; the list is a single tab stop. Within the list, Arrow keys move between rows; the map and its countries are reached from the list.
- **Keyboard, Arrow keys in the list:** move to the previous or next country; each country lights up on the map with its card as focus lands.
- **Keyboard, Home and End:** go to the first or last country in the list.
- **Keyboard, Enter on the map or a focused country:** zooms the map to that country's part of the world; Enter again returns to the whole world.
- **Keyboard, Escape:** closes an open menu and returns focus to its trigger.
- **Keyboard, period, measure and tabs:** follow the arrow-key conventions of tab lists and radio groups.

## Motion (functional)
- Hovering or focusing a country or row lights both and fades the other countries slightly; the card fades in and out.
- Loading: the placeholder map pulses in tone, looping.
- Measure change: map tones cross-fade.
- With reduced motion requested, nothing fades, pulses or slides; all changes apply instantly.

## Accessibility
- The map is one image with a name stating its measure. Every value shown on the map is also present in the ranked list, which assistive tech can walk row by row.
- Each list row has a name that includes the country, the measure, the value and the movement in words, for example "Country: Visibility 12.3 percent, up 4.0 percent on the period before".
- The tab bar, period selector and measure selector follow their ARIA tab and radio group patterns.
- Filter buttons and the chart-config button are menus and expose menu semantics.
- Focus rings show for keyboard focus only, and they sit inside the edge of rows and segmented buttons so they are not clipped.
- Tab changes and selected states are announced; the answer count is announced when it changes.
- When loading, the regions panel is busy.

## Responsive
- On narrower screens the regions panel stacks: the map on top, the list beneath it.
- On phone width the filter buttons share one row, and the tab bar scrolls sideways inside its own container. The page itself does not scroll sideways.
- The chart-config zoom presets make the map usable on small screens; the map scales to the width of its panel.
- Layout options: an inset layout (the content sits inside a framed container) and a flat layout (the content fills the page). Both keep the same behaviour.

## Composition hints
Tab list with overflow menu, segmented period control, filter menus, choropleth map as one image with per-country hit areas, legend bar, measure radio group, ranked list with per-row buttons, card popover, menu with zoom presets and toggle, app shell with sidebar, skeleton placeholders, dark theme via ancestor.

## Acceptance checks
1. Choosing a tab calls `on_tab_change` with that tab; the Regions tab is shown selected when it is the current page.
2. The answer-count button shows `answer_count` and activating it calls `on_answers`.
3. The period control offers 7 days, 15 days, 30 days and custom; one is active at a time.
4. Choosing the Share of Voice measure recolours the map and re-sorts the list by share of voice.
5. Hovering a country lights its map area and its list row together, and shows its card.
6. Pressing Tab from the top bar reaches the list as one stop; Arrow keys move through rows and each row's country lights on the map.
7. Home moves to the first row and End to the last.
8. Enter on a focused country zooms the map to its part of the world; a second Enter returns to the whole world.
9. The chart-config menu offers zoom presets and a shading toggle; turning shading off makes all present countries one tone.
10. With `is_loading` true, the map is neutral and pulsing, the list shows placeholder rows, and the panel is busy.
11. With `is_empty` true, the map stays neutral with a note, and the list shows the same note in place of rows.
12. Each list row's accessible name includes the country, measure, value and movement in words.
13. With reduced motion requested, hover fades and loading pulse are off.
14. At phone width there is no horizontal page overflow; only the tab bar scrolls, inside its own container.
15. A negative change is shown with a minus sign and an unfavourable word in its accessible name; a positive change with a plus sign.

## Demo data (for the gallery; our own values)
- Workspace name: "Harbor Labs".
- Heading: "Regional Visibility".
- Default tab: Regions.
- Answer count: 4800.
- Reading date: the last day of the 30-day period.
- Regions: about a dozen countries with visibility from 6 to 65 percent, spanning all three continents in the zoom presets; each with a small positive or negative change in each measure.
- Measure: visibility selected by default.
- Period: 30 days selected by default.
- No filters active.
- Chart config closed; shading on.

Visible at rest: sample data; the top-ranked country most intensely shaded; the list sorted by visibility descending; no row selected; no card shown; no loading or empty state.
