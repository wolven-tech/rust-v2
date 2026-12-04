# Prompt Volume Explorer

Source item: affectUI Pro `screens/prompt-explorer` (functional reference only; see README).

## Purpose
A research screen for questions people put to AI assistants. The user types a prompt or keyword into one large field on a calm gradient hero, sees completions from a list of known prompts with how often each is asked per month and how that moved, and can analyse what they typed. Below the hero, two ranked lists show popular and trending keywords for the same brand. Used as the entry point for prompt and keyword research, not for chatting with an assistant and not for charting numbers over time.

## Data
| Field | Type | Meaning |
|---|---|---|
| `workspace` | string | Name shown in the sidebar and the brand whose mentions the analysis counts. |
| `title` | text | Heading over the field. |
| `prompts` | list of `{id, text, volume, change, trend?}` | Completion source for the field. `volume` is monthly asks; `change` is the movement since last month; `trend` is twelve monthly values for a sparkline. |
| `popular` | list of `{id, text, volume, change, trend?}` | Popular keywords, shown on the left of the lists. |
| `rising` and `falling` | list of `{id, text, volume, change, trend?}` | Trending keywords, shown on the right. A switch chooses which list is visible; the same rows, one list at a time. |
| `on_analyse(texts, mode)` | function | Receives the typed text split into lines and the mode, `keyword` or `url`. Returns results, immediately or as a promise. Result: `{text, volume, change, trend, share}` where `share` is how often answers mention the brand, 0 to 1. When absent, the screen generates steady sample numbers so the screen still works. |
| `on_navigate(label)` | function, optional | Called with the label of a sidebar item when the user uses it. |
| `loading` | boolean | Shows placeholder rows in place of the keyword lists. The field remains usable. |
| `empty` | boolean | No keyword data. Both lists say so in words. |
| `class_name` | string, optional | Extra styling hook on the root. |

Number display: volumes shorten to a compact form (for example 549.4k, 1.2M, 1.2B). Change is shown as a signed figure with a direction. Shares show as whole percentages.

## Anatomy
In reading order, top to bottom:
1. Breadcrumb and page heading, outside the component when used as a page.
2. Hero: a gradient area containing the heading and the prompt field.
3. Prompt field: a single text area card with a leading search glyph, a Bulk analysis switch and an Analyse button. The relevant searches list opens directly beneath it, joined to it as one card.
4. Analysis panel (after Analyse): a card with a title, a close control and a small table of results: prompt, prompts per month, change, twelve-month trend and mentions-you share with a bar.
5. Keyword area: two cards side by side.
   - Popular keywords (left): ranked rows with the keyword, its volume and its change.
   - Trending keywords (right): the same row shape, with a switch that chooses between rising and falling views and a sparkline beside each row.
6. Sidebar (page context only): workspace name, search, a short list of sections, and a footer with onboarding progress.

Rows in the keyword lists are buttons. Each row carries its keyword as the name, and volume and change as values.

## States
- **Idle:** heading and empty field; keyword lists populated; no analysis panel.
- **Typing:** the field holds the text. Relevant searches are drawn from `prompts` matching the text. The open list is the specified behaviour; confirm it against the data.
- **Relevant searches open:** a listbox under the field with matches. One item is highlighted at a time; none is highlighted on open unless the user moves into the list.
- **Bulk analysis on:** the field accepts several lines; Enter adds a new line instead of analysing.
- **Analysing:** the analysis panel appears with the result rows once `on_analyse` settles. The panel rises in above the keyword lists.
- **Analysis closed:** the panel is removed; the field keeps its text.
- **Loading:** keyword lists show placeholder rows; the field and hero are unchanged.
- **Empty:** both keyword lists show a short message in words, one per list; the field still works.
- **Rising view / Falling view:** the trending list shows the chosen set; the switch shows which is selected.
- **Dark theme:** the hero gradient changes to a dark variant. Chosen by the host, signalled by an ancestor that carries the dark theme.

## Interactions
- **Pointer, field:** focuses the field; typing edits the text.
- **Pointer, relevant search row:** picks that search into the field and closes the list.
- **Pointer, Analyse:** analyses every line when Bulk analysis is on, otherwise the single text.
- **Pointer, Bulk analysis switch:** toggles bulk mode. Turning it off keeps the first line.
- **Pointer, keyword row:** selecting a keyword places it into the field and runs analysis on it (implementer decides whether this is immediate; default is to fill and analyse).
- **Pointer, rising/falling switch:** changes the trending list.
- **Pointer, close on analysis panel:** removes the panel.
- **Keyboard, Down or Up in the field:** moves the highlight through the relevant searches; opens the list if closed and matches exist.
- **Keyboard, Enter in the field:** when a search is highlighted, picks it; otherwise analyses the typed text. In Bulk analysis, Enter inserts a new line.
- **Keyboard, Cmd or Ctrl with Enter:** analyses every line in Bulk analysis.
- **Keyboard, Escape:** closes the relevant searches.
- **Keyboard, Left or Right:** moves between the Prompts and Page groups, and between Rising and Falling.

## Accessibility
- The field is a combobox. Its suggestions form a listbox; the highlighted item is announced as the user moves through it.
- Each keyword row is a button named with its keyword, volume and change in words.
- Switches are radio groups (rising/falling) and a switch (Bulk analysis). The current choice is announced.
- Focus rings appear for keyboard users only. The field itself shows a firmer edge when focused rather than a ring.
- The analysis result table is a real table with column headers; sparklines are decorative and hidden from assistive tech, with the twelve-month direction described in the row's label where useful.
- Reduced motion: the hero light stays still and panels appear without sliding.
- Contrast meets the kit's standard in both themes.

## Motion (functional)
- The hero light drifts on several slow, independent loops so the gradient keeps shifting. Frozen under reduced motion.
- Relevant searches drop open under the field as the user types, joined as one card.
- Analysis results rise in above the keyword lists when they arrive.

## Responsive
- Desktop: the two keyword cards sit side by side.
- Narrower widths: the two cards stack, popular first, trending second.
- Result rows drop the year column and the share column when the width is small; the volume and change remain.
- The gradient fades out before the keyword area begins, so the lists always sit on a plain background.
- Long keywords end with an ellipsis; the full text is shown on hover or focus.
- On phones: the hero heading and field shrink; the field text is large enough that mobile browsers do not zoom on focus; sparklines step back to a simpler form or are hidden.

## Composition hints
- Page frame with a sidebar for the page context; the component itself is the main column.
- Text area with an inline action row.
- Switch for bulk mode; segmented control or switch for rising/falling.
- Table for analysis results.
- Sparkline for trends.
- Listbox for relevant searches.
- Number formatting utility for compact volumes.

## Demo data (ours)
- Workspace: "Brightline".
- Prompts: "best running shoes for flat feet", "how to choose a trail running shoe", "brightline vs competitor sneakers", "ai answer engine optimisation basics", "sustainable footwear brands" with monthly volumes in the tens of thousands and small changes.
- Popular keywords (seven): "brightline", "brightline vs competitor", "brightline ai visibility", "gear buying guide", "answer engine optimisation", "content strategy", "product comparison".
- Rising keywords (seven): "generative ai tools", "answer engine optimisation", "generative ai", "brand visibility", "search overviews", "ai content review", "content seo".
- Falling keywords: a shorter set of our own terms, all with negative change.
- Analysis result rows: the typed phrase with its volume, change, twelve-month trend and a share of mentions.

Visible at rest: hero with the heading and empty field; popular list with seven rows; rising list with seven rows; no analysis panel; no relevant-searches list.

## Acceptance checks
1. Typing text into the field and pressing Analyse adds an analysis panel with one result row for the typed text, showing volume, change, trend and a mentions-you share as a percentage.
2. With Bulk analysis on and three lines typed, Cmd or Ctrl with Enter produces three result rows; Enter alone adds a fourth empty line rather than analysing.
3. Down arrow in the field highlights the first relevant search; Enter picks it into the field; Escape closes the list and keeps the text.
4. Left and Right move between the Prompts and Page groups; Left and Right on the trending switch move between Rising and Falling.
5. Switching from Rising to Falling replaces the trending rows with the falling set and updates the switch's selected state.
6. With `loading` true, both keyword lists show placeholders and the field still accepts input and Analyse.
7. With `empty` true, each keyword list shows a short message in words.
8. Each keyword row is reachable by Tab and activates on Enter or Space; its accessible name includes keyword, volume and change.
9. With reduced motion on, the hero light does not move and no panel slides in.
10. At phone width there is no horizontal page scroll; the field text is large enough that mobile browsers do not zoom on focus; the two lists stack with popular first.
11. A volume above one thousand shows in compact form (for example 1.2k), and a volume above one million shows in millions form.
12. A keyword too long for its row ends with an ellipsis and the full keyword is available on hover or focus.
13. Closing the analysis panel removes it without clearing the field text.
14. Dark theme: the hero and cards follow the dark variant without losing legibility of volumes and change values.
