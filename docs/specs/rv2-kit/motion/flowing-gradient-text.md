# Flowing Gradient Text

Source item: affectUI Pro `motion/gradient-text` (functional reference only; see README).

## Purpose
A word or phrase whose letters are filled with a gradient that keeps flowing, and that sweeps a gradient across the text the first time it appears on screen. Used for a single emphasised phrase in a headline.

## Data
- `text`: the words to render.
- `emphasis_range`: the part of `text` that carries the gradient (default: the whole text).
- `replay_enabled` (boolean): shows a replay control.
- `gradient_token`: name of a gradient in the design system (the caller chooses it).
- `play_on_view` (boolean, default true).
- `extra_classes`.

## Anatomy
In reading order:
1. Text: each letter, filled with the gradient inside the emphasised range; plain text outside it.
2. Optional replay control under the text.

## States
- Waiting: before first view, the text shows its base fill.
- Sweeping: the first time the text enters view, the gradient sweeps across it once.
- Flowing: after the sweep, the gradient keeps moving through the letters slowly.
- Replaying: after the replay control is used, the sweep runs again from the start.
- Reduced motion: text shows the gradient as a fixed fill with no sweep or flow.

## Interactions
- Replay control: restarts the sweep.
- Pointer over the text: no effect.
- Focus on the replay control: shows its focus ring.

## Motion (functional)
- The sweep runs once on first view, from the start of the text to the end.
- Flow is continuous and slow; the gradient moves through the letters as a liquid would.
- Replay restarts the sweep only; it does not change the flow.
- With reduced motion preferred, the fixed gradient is shown with no sweep or flow.

## Accessibility
- The text is the accessible name; the gradient is decorative.
- The replay control is a button named "Replay animation".
- Gradient contrast against the background must meet the text contrast requirement; the caller chooses a gradient that does.

## Responsive
- Font size and line breaks follow the container; the emphasised range keeps its gradient across line breaks.
- Phone width: unchanged behaviour; text wraps.

## Composition hints
- Text span with a gradient fill (clip), intersection observer for first view, button (replay).

## Acceptance checks
1. The sweep runs once when the text first comes into view and not again while scrolling.
2. Replay restarts the sweep from the start.
3. The emphasised range carries the gradient; text outside it is plain.
4. With reduced motion preferred, the text shows the fixed gradient and no sweep or flow.
5. The replay control is reachable by keyboard and named.
6. At phone width the text wraps and nothing scrolls sideways.

## Amendment 5: structure and demo

Archetype: display headline on two lines with one emphasised phrase, and a replay control beneath it.

Visible at rest:
- Headline at the display heading token, two lines, centred.
- Emphasised phrase: the last two words of the second line, carrying the gradient. The rest of the headline is plain text.
- Replay control centred below the headline.

Gallery demo: "Every figure traces back to its source." Emphasis: "its source."

Motion, settled frame: gradient fully shown after the sweep; flow continues slowly.
Moves: the sweep runs once across the emphasised phrase on first view. Replay restarts the sweep. The flow continues throughout.
Reduced motion: fixed gradient, no sweep, no flow.

Acceptance checks (continued):
7. The headline uses the display heading token and sets on two lines at desktop width.
8. Only the emphasised phrase carries the gradient; the first line is plain text.
9. The replay control is centred under the headline.

## Amendment 9: dark theme and narrow widths

**Replaces:** none. Checks 1 to 9 stand. The Responsive line "Phone width: unchanged behaviour; text wraps" is made concrete below.

**Dark theme:**
- The emphasised span is painted with its gradient clipped to its glyphs. Letters outside the span keep the base text token.
- The gradient token the caller names must have a dark-theme value. When it has none in the active theme, the span falls back to the plain text token. The span is never rendered empty or transparent.
- After the sweep, the letters of the emphasised span show more than one fill value.
- The replay control's label, border and focus ring take dark-theme tokens and stay visible against the page surface.

**Narrow width (390):**
- The headline wraps to as many lines as it needs. The emphasised span keeps its gradient on every line segment it occupies.
- No word is split across lines to make the text fit.
- The replay control stays centred below the text and keeps a touch-sized target.

**Acceptance checks (continued)**
10. In a dark 1280 render, after the sweep, the letters of the emphasised span show more than one fill value and the letters outside it show one fill value.
11. Markup marks the emphasised span as the only element carrying the gradient; the other spans of the headline carry none.
12. With a gradient token that has no dark-theme value, the emphasised span renders in the plain text token and stays readable.
13. In dark, the replay control's border, label and focus ring each meet the non-text contrast requirement against the page surface.
14. At 390 the headline wraps without splitting any word, and the emphasised span keeps its gradient on each line it occupies.
15. At 390 the replay control is centred below the text, reachable by keyboard, and the page has no horizontal scroll.
