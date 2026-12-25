---
name: rv2-isa
description: Build or change Dioxus UI on rust-v2's UI crates (rv2-ui, rv2-kit, rv2-shadcn, rv2-affect) in rust-v2 and every product forked from it. Use before writing any RSX in apps/*/src, when choosing a screen, block or component for an intent ("a login screen", "a delete button", "a figure with a trend"), when writing docs/design/SCREENS.md, when `rv2-isa check`, `compose --check` or `screens --check` fails, or when asked what the kit offers.
---

# Building UI on the rv2 crates

**Start every page from a prebuilt screen or block.** Four crates, one index:
`rv2-ui` (tier 1, the instruction set), `rv2-kit` (2), `rv2-shadcn` (3) and
`rv2-affect` (4); `docs/design-system/README.md` has the map. `cargo xtask
compose` fails a routed page that mounts no root from a `Screens` or `Blocks`
module, holds more than 40 raw elements, or has no row in
`docs/design/SCREENS.md`. A waived page, or one listed in
`.rv2/compose-ratchet.toml`, needs no row and skips the prebuilt rule.

An app does not style elements. It states intent through `rv2-ui`'s closed
vocabulary: **instructions** (components), **operands** (enums such as
`Variant`, `Verdict`, `Width`) and **registers** (colour tokens named for their
job). `class` carries layout only, never colour, type or radius (UI5). The
rules are UI1–UI9 in `docs/architecture/003-ui-semantic-isa.md`.

For UI an agent places at runtime rather than RSX you write, see the
`rv2-a2ui` skill; `rv2-isa catalog` lists what an agent may place.

## Install once

```sh
cargo install --git https://github.com/wolven-tech/rust-v2 rv2-isa
```

In a repository that pins `rv2-ui` by git revision, install the same revision
(`--rev <sha>`) so the embedded index describes the kit you compile against.
A fork carries `foundation.toml` (`[foundation]`, `commit`, `contract_version
= 3`); there `cargo xtask compose` installs rv2-isa at that commit itself, and
`rv2-isa index --write` refuses.
Inside a workspace that carries `crates/rv2-ui` (rust-v2 and its forks),
`find`/`show`/`list` read that copy's source directly.

## The loop

1. **Find the screen or block for the page.** `rv2-isa find "<what the page
   must do>"` answers across all four crates, one row per intent, lowest tier
   first, each with its key, gallery path and alternatives (`--crate <name>`
   for one crate, `--flat` to ungroup). `rv2-isa list` prints every intent.
   Search by job, not by HTML tag. Take the first answer unless its props
   cannot express the job; then try its alternatives in order.
2. **Read it before using it.** `rv2-isa show <Name|key>` prints the props
   (which are required, what the defaults are), the import, the `Cargo.toml`
   line, the theme to render once at the root, the gallery path and the
   alternatives; for `rv2-ui` instructions also the `/kit` example and the
   tests that pin it. A bare name picks the lowest tier; pass the key
   (`rv2-shadcn::blocks::login_01::Login01`) to pick exactly. Copy the shape;
   do not guess prop names.
3. **See what it is made of.** `rv2-isa related <Name|key>` lists its parts,
   what it composes, what composes it and its alternatives.
4. **Record the page.** One row in `docs/design/SCREENS.md` per routed page,
   its Index keys column naming the prebuilt key it mounts (or
   `waived: <kind>`). `rv2-isa screens --check --plan` holds the file before
   any code exists.
5. **Compose.** Mount the prebuilt root in the page's own body; fill the gaps
   with instructions inside instructions. Form blocks are controlled: the page
   owns the values, the submit handler, `error` and `busy`. If no operand
   gives the look you need, that is a missing operand to add to the kit, not
   a `class` to override (UI5). If nothing fits, say so; do not hand-roll
   markup. App code never writes rv2-shadcn's `sh:` classes.
6. **Run the gates.** `cargo xtask compose` (both composition checks, in
   seconds) and `rv2-isa check` (raw `button`, `input`, headings and links in
   `apps/*/src`; add `--src <dir>` for other layouts). A raw element that is
   genuinely the subject of the page (a skip link, demonstrated markup) is
   marked `isa-raw-ok: <why>` on its line or the comment directly above. A
   page that cannot mount a prebuilt root is waived only by
   `isa-compose-ok: <kind> <why>` with kind `not-found`, `auth-callback`,
   `legal` or `gallery`, and the check verifies each.
7. **Open the page.** No test renders it. `dx serve --package <app> --platform
   web` and use the thing you built, at phone width too. A login form once
   shipped unable to submit with every test green.

## In rust-v2 itself

- `cargo xtask ci` runs `rv2-isa`'s scans and the composition gates, and
  fails when any generated index file is stale.
- After adding, removing or changing a public component in any of the four
  crates, run `cargo run -p rv2-isa -- index --write` and commit what it
  writes (`kit-index.*`, `library-index.json`, `library/`, `kit-graph.json`).
- A new root in rv2-kit, rv2-shadcn or rv2-affect needs a row in
  `docs/design-system/equivalents.md`; `tooling/isa/unmapped-ratchet.txt`
  fails when a crate's unmapped count rises.
- A new public `rv2-ui` component needs a row in the Instructions table of
  `docs/architecture/003-ui-semantic-isa.md`, and an external consumer named
  there if no app here uses it (UI8). The index build fails without the row.
  Give it a `/kit` fixture in `apps/web/src/kit_*.rs`: that is where its
  example in the index comes from. The other three crates need neither; their
  intent is the first sentence of the doc comment.
