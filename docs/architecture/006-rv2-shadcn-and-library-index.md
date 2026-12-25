# 006: rv2-shadcn and one library index for agents

## Decision

rust-v2 ships a fourth UI crate, `crates/rv2-shadcn`: a Dioxus 0.7 port of
shadcn/ui's MIT `new-york-v4` registry, pinned at `shadcn-ui/ui`
`b37b8de86abf8da35698ac8a0249118959330ed6`. The port covers all 61 component
files in `ui/` and all 27 blocks (`dashboard-01`, `login-01`…`05`,
`signup-01`…`05`, `sidebar-01`…`16`). `_registry.ts` also lists `toast`, but
`ui/toast.tsx` is absent at the pin (Sonner replaces it), so `toast` is
excluded. Inside the crate its Tailwind classes carry the prefix `sh:` and
compile into a stylesheet the crate ships itself.

`rv2-isa` becomes the index for every UI crate rather than for `rv2-ui` alone.
It covers `rv2-ui`, `rv2-kit`, `rv2-shadcn` and `rv2-affect`, ranked by tier
in that order. It also generates a component knowledge graph. A hand-kept
equivalents table maps intents across the crates, and ratchets hold the share of
unmapped and undocumented components so it can only fall. The `rv2-isa` skill,
and the bet skills that call it, route every UI choice through this index.

Using prebuilt screens is enforced, not suggested:
- `rv2-isa compose --check` fails a routed page that mounts no prebuilt
  screen or block.
- `rv2-isa screens --check` fails a SCREENS.md that does not resolve against
  the index.
- The template's own pages start on prebuilt screens, so a fork starts visual.
- A retrofit audit names the screen or block each existing bet page should
  adopt.

## Context

- `crates/rv2-ui` is the semantic instruction set (`003-ui-semantic-isa.md`,
  UI1–UI9), styled with Tailwind against the registers in
  `crates/rv2-ui/assets/theme.css`. Those registers include `--color-accent`,
  the focus ring, used as `ring-accent`.
  - `tooling/isa` (`rv2-isa`) indexes only this crate
    (`KIT_SRC = "crates/rv2-ui/src"`, `tooling/isa/src/index.rs:20`) and writes
    `docs/design-system/kit-index.{md,json}`.
  - The binary embeds that JSON (`EMBEDDED`, `tooling/isa/src/main.rs`). The file
    is 193,212 bytes and covers 88 components.
- `crates/rv2-affect` holds 74 MIT affectUI ports
  (`005-rv2-affect.md`, AF1–AF9).
  - Each port has its own CSS, and `--aui-*` hooks bridge it to the rv2
    registers.
  - Several components still call `document::eval`: `popover::listen`
    (`pub(crate)`, `popover.rs:240`), dialog's `showModal` script
    (`dialog.rs:59-67`), `otp_input`, `resizable` and `date_picker`.
    `tooling/xtask/kit-eval-ratchet.txt` holds those counts.
  - Its pure placement functions `popover::place` and `flip_side` are `pub`
    (`popover.rs:136,153`).
- `crates/rv2-kit` holds clean-room rebuilds of affectUI Pro items, specified
  in `docs/specs/rv2-kit/` (AF7).
- `crates/rv2-gallery/src/registry.rs` has one `Entry` per kit module and per
  affect item. `tests/registry.rs` requires unique slugs. The affect items
  already own plain slugs such as `button` and `card`.
- Bet placement (`bet-ritual` stage 6) tells agents to run `rv2-isa find` and
  `show` and to "prefer an existing kit screen or block". `find` cannot return
  a kit or affect item.
- `tooling/xtask/src/styles.rs` compiles each app's `assets/input.css` with the
  Tailwind v4.3.3 standalone binary. On first use it downloads the binary with
  `curl` from GitHub releases, and does not verify a checksum. `source(none)` is
  set, so a crate's classes compile only where the input names it with
  `@source`.
- Gates that a new UI crate meets:
  - the wasm32 boundary list (`tooling/xtask/src/gates.rs`);
  - the no-eval scan (`tooling/xtask/src/kit_eval.rs`, `CRATES`);
  - `no_hardcoded_hues` (`gates.rs:132`), which fails on `bg-white`,
    `text-black`, `{prefix}-{palette}-{shade}` and the like in any
    `crates/**/*.rs` file.

## Design

### rv2-shadcn: the crate

- **Layer 2, WASM-safe, opt-in, outside the instruction set.** This follows
  `rv2-affect` (AF1, AF2, AF6). UI5–UI7 stay stated against `rv2-ui`.
  Nothing in `rv2-ui`, `rv2-affect` or `rv2-kit` depends on it. It depends on
  `rv2-affect` only for the pure functions `popover::{place, flip_side}` and
  their types.
- **No eval, from the first commit.** `crates/rv2-shadcn` joins `kit_eval`'s
  `CRATES` with no ratchet line, so its eval count is zero and stays zero. Its
  browser calls go through `web-sys` and `wasm-bindgen` closures in
  `src/dom.rs`, behind `cfg(target_arch = "wasm32")`:
  - `HtmlDialogElement::show_modal` and `close`;
  - `add_event_listener` and `remove_event_listener`;
  - `match_media`;
  - the `cookie` setter;
  - `set_timeout` and `clear_timeout`;
  - `scroll_by`.

  It does not reuse the eval-based helpers of `rv2-affect`. On native targets
  the same functions are no-ops, so `dioxus-ssr` tests render.
- **Layout and names.** Each registry item gets one module:
  `src/components/<slug>.rs` (`alert_dialog`, `input_otp`, …) and
  `src/blocks/<slug>.rs` (`dashboard_01`, `login_03`, …). A block's
  sub-components live under `src/blocks/<slug>/`. Every registry module is
  `pub`; three helper modules are private (`components::orientation`,
  `blocks::docs`, `blocks::links`), so `components/` holds 62 files for the 61
  registry items.
  Exported component names follow shadcn's (`Button`, `DialogContent`,
  `SidebarProvider`).
  - The **root** of a module is the component whose name is the module name
    in PascalCase (`dialog` → `Dialog`). The module's other components are its
    **parts**. The module is the one a component is keyed at, so a component
    re-exported from a private `view` or `render` submodule counts under the
    re-exporting module. A module with no such name treats every component
    as a root. The same rule applies in every indexed crate.
- **Props mirror the React props.**
  - String unions become enums (`ButtonVariant`, `ButtonSize`).
  - A `ReactNode` slot becomes an `Element`.
  - `asChild` becomes `as_child: bool`.
  - Controlled pairs become `open: Option<bool>` plus
    `on_open_change: EventHandler<bool>`.
  - `class: Option<String>` is the caller's override, merged as described
    under Styling.
  - Each part sets the `data-state` / `data-side` / `data-orientation`
    attributes its Radix original sets. shadcn's classes key off them
    (`data-[state=open]:…`), so these attributes are a contract, tested per
    component.
- **Every public component has a `///` doc comment.** Its first sentence is
  the component's intent in the index. `rv2-isa index` fails in `Strict` mode
  when an `rv2-shadcn` component lacks one.

### rv2-shadcn: styling

- **Prefixed Tailwind.** `crates/rv2-shadcn/assets/input.css` imports
  Tailwind with `prefix(sh)`, so every class the port uses is shadcn's class
  with `sh:` in front (`sh:bg-primary sh:text-primary-foreground
  sh:data-[state=open]:animate-in`).
  - Tailwind v4's prefix also namespaces the theme variables (`--sh-color-*`),
    so neither the utilities nor the variables can collide with an app's
    `tailwind.css` or with rv2-ui's `--color-accent`.
  - **`sh:` exists only inside the crate.** Only `crates/rv2-shadcn/src` is
    compiled into `shadcn.css`, so a `sh:` class anywhere else would match no
    rule.
    - An app or bet composes `rv2-shadcn` components through their props and
      never writes `sh:`.
    - The `class` override an app passes is unprefixed, and it carries layout
      only (UI5), compiled by the app's own Tailwind build.
    - Gallery demos under `crates/rv2-gallery/src/shadcn/` follow the same
      rule. Their layout uses the gallery's own `gl-*` classes, as the
      existing demos do, because no app's Tailwind build scans
      `crates/rv2-gallery`.
    - **The scan.** A `sh:` token is a match of `(^|\s)sh:[a-z\[\-]` inside
      any string literal, wherever it is built (`class:`, `cn(`, `format!`, an
      `if` branch). `cash:`, `hash:`, `flash:` and `backslash:` do not match,
      and a negative test pins that.
      - `rv2-isa check` fails on such a token in any scanned app source.
      - An `xtask` scan fails on one in any tracked `.rs` file outside the
        allow-list: `crates/rv2-shadcn/**` (sources and tests), `tooling/isa/**`
        and the scanner's own file in `tooling/xtask/src/`.
  - Porting a shadcn snippet into the crate is mechanical: prefix every class
    with `sh:`. Using a shadcn snippet in an app means writing the same
    component tree in RSX with the snippet's own classes dropped, because the
    variants are props.
- **Compiled once, shipped with the crate.** `cargo xtask styles` gains a crate
  target. It compiles that input (`source(none)`, `@source "../src"`) into two
  committed files, both linked by `ShadcnTheme` through `asset!()`:
  - `crates/rv2-shadcn/assets/shadcn.css`: utilities, theme variables and the
    `sh` keyframes, always linked;
  - `crates/rv2-shadcn/assets/shadcn-base.css`: Tailwind's preflight, linked
    only with `ShadcnTheme { base: true }`. It serves an app that has no
    Tailwind build of its own, and is off by default so an rv2 app does not
    load preflight twice.

  An app or a bet that depends on the crate by git gets the styles without
  naming the crate in its own Tailwind input. An app must not also `@source`
  the crate. The style freshness check covers both files.
- **Theme bridge.** `assets/rv2-bridge.css` sets shadcn's semantic variables
  (`--sh-color-background`, `-foreground`, `-card`, `-popover`, `-primary`,
  `-secondary`, `-muted`, `-accent`, `-destructive`, `-border`, `-input`,
  `-ring`, `-chart-1`…`5`, `-sidebar-*`, `-overlay`, and `--sh-radius`) from
  rv2 registers. shadcn's neutral value is the fallback (AF4's rule). There is
  a dark block under `.dark` and `[data-theme="dark"]`.
  - The input declares
    `@custom-variant dark (&:where(.dark, .dark *, [data-theme="dark"], [data-theme="dark"] *))`,
    so `sh:dark:` follows the rv2 theme attribute and not the OS setting.
- **No raw hues.** shadcn hard-codes colours in 8 files:
  - `text-white` and `bg-black/50` in 7 `ui/` files;
  - `fill-green-500` and `fill-green-400` in `dashboard-01`'s
    `data-table.tsx`.

  The port uses a bridge variable instead (`sh:text-primary-foreground`,
  `sh:bg-overlay/50`, and `sh:fill-success` from a `--sh-color-success`
  bridged to `--color-takeable`). `no_hardcoded_hues` covers the crate
  unchanged.
- **Animation.** shadcn's `tw-animate-css` is an npm package, which the
  standalone binary cannot load. The animation utilities used by the 13
  component files are ported into `assets/animate.css`, imported by the input,
  with its MIT notice in `LICENSE-tw-animate-css`. They are disabled under
  `prefers-reduced-motion: reduce`.
- **Class merging.** `src/class.rs` provides `cva`-style variant tables and
  `cn(base, override)`. When an override class conflicts with a base class in
  the same utility group, `cn` drops the base class, as `tailwind-merge` does.
  The groups covered are the ones the ported files use: spacing, sizing,
  colour, typography, radius, border, display, position and gap.
  - Grouping compares each class with its `sh:` prefix and variant chain
    removed. An unprefixed app override such as `w-full` therefore replaces
    the base `sh:w-9` (the base is dropped, the override kept), and the
    result does not depend on the order of the two stylesheets.
  - A table test pins each group, including prefixed-base and
    unprefixed-override rows.
  - An override class outside those groups is appended.
- **Class rule for apps.** UI5 still governs what an app writes: an app's own
  `class` on an `rv2-shadcn` component carries layout only and is
  unprefixed. The crate's own `sh:` classes are shadcn's styling and are not
  app code.

### rv2-shadcn: behaviour

shadcn borrows behaviour from libraries; the port rebuilds it in Rust:

| shadcn depends on | rv2-shadcn |
|---|---|
| Radix Dialog, AlertDialog, Sheet | `<dialog>` with `show_modal()` via web-sys: browser focus trap, inert page, Escape closes, focus returns to the element focused before the open |
| Radix Popover, Tooltip, HoverCard, DropdownMenu, ContextMenu, Menubar, Select, NavigationMenu | placement from `rv2_affect::popover::{place, flip_side}`, re-measured on scroll and resize listeners (no animation-frame loop); roving focus and typeahead in `src/primitives/roving.rs` |
| Radix Accordion, Collapsible, Tabs, Toggle, ToggleGroup, RadioGroup, Checkbox, Switch, Slider, Progress, ScrollArea, Separator, AspectRatio, Avatar, Label; `radix-ui` Direction | Rust state, ARIA and keyboard model per the WAI-ARIA pattern the Radix part implements; `dir` passes through as an attribute |
| `cmdk` (Command), `@base-ui/react` (Combobox) | filter, rank and roving listbox in Rust |
| `react-day-picker` (Calendar) | month grid and keyboard model in Rust; civil-date maths (days in month, weekday, ISO week) in `src/primitives/date.rs`, with no date crate |
| `input-otp` | a Rust input model: one hidden input, per-slot rendering, paste spreads across slots |
| `vaul` (Drawer) | `<dialog>` plus pointer-drag dismissal past a threshold |
| `embla-carousel-react` (Carousel) | CSS scroll-snap; prev and next call `scroll_by` one slide |
| `react-resizable-panels` (Resizable) | pointer-drag and keyboard resize of flex basis, in Rust |
| `sonner` (Sonner) | a toast region and queue; each toast's timer is owned by its component and cleared on unmount or dismiss |
| `recharts` (Chart) | `ChartContainer`, `ChartTooltip`, `ChartLegend` and area, bar and line marks as inline SVG. Series colours go in the container's `style` as `--color-<key>` custom properties; the original's `dangerouslySetInnerHTML` `<style>` has no counterpart |
| `react-hook-form` + `zod` (Form) | `Form`, `Field` and message layout parts; validation belongs to the caller |
| `@shadcn/react/message-scroller` (Message Scroller) | a scroll container that stays pinned to the bottom unless the user has scrolled up |
| `next-themes` (Sonner theme) | none: the theme comes from rv2's `data-theme` |
| `lucide-react` (80 imports), `@tabler/icons-react` (7) | the icons used are inline SVG constants in `src/icons.rs`, with `LICENSE-lucide` (ISC) and `LICENSE-tabler` (MIT) |
| `@tanstack/react-table`, `@dnd-kit/*` (dashboard-01's data table) | a Rust table model (sort, row select, paginate, column visibility) and drag-reorder of rows by pointer and keyboard, local to `blocks/dashboard_01/` |

- Global listeners (Sidebar's Cmd/Ctrl+B, the mobile media query, positioning
  on scroll and resize) are added when the component mounts and removed when it
  unmounts. The closure handle is owned by the component, so none outlives it.
- Where a port is less faithful than the original, the module doc lists the
  gaps under `Port losses`.
- **Blocks** compose only `rv2-shadcn` components. Their data comes in through
  props with rv2 demo defaults, so a bet swaps in its own data.
- **Licences.** `LICENSE-shadcn` (MIT), `LICENSE-lucide`, `LICENSE-tabler`
  and `LICENSE-tw-animate-css`. `Cargo.toml`'s description names the pinned
  commit.
- **Gallery.** `registry.rs` gains `Source::Shadcn` and one `Entry` per
  component and block. Slugs are prefixed `shadcn-` (`shadcn-button`,
  `shadcn-dashboard-01`), so `slugs_are_unique` holds. Demos live under
  `crates/rv2-gallery/src/shadcn/`. `tests/registry.rs` fails when an
  `rv2-shadcn` module has no entry.

### The library index

- **Identity.** A component's key is `<crate>::<module path>::<Name>`
  (`rv2-shadcn::components::button::Button`). Its `path` is the Rust import
  path (`rv2_shadcn::components::button::Button`).
  - The module path comes from walking the crate's public surface from
    `lib.rs`: `pub mod` declarations, plus `pub use` items that re-export a
    component from a private module. A re-exported component is keyed at the
    module that re-exports it. For example, `TokenReadinessNet` in a private
    `mod view` with `pub use view::*` in `components/token_readiness_net.rs`
    gets the key `rv2-kit::components::token_readiness_net::TokenReadinessNet`.
    A component reachable by neither route is not indexed, so every indexed
    `path` imports. Tests pin `TokenReadinessNet`, `TransitRouteMap` and
    `StepLoopRow` as indexed. A further test pins as unindexed the five parts
    in `delegated_run_chat`'s private `mod parts`, which reach no public path
    because they come in through a private `use parts::{…}`. The ratchets do
    not count unindexed components.
  - Names repeat across crates; keys do not.
  - `TypeDoc` gains the same `crate_name`, so operands resolve per crate.
- **Sources read**, all relative to the workspace root:
  - `crates/{rv2-ui,rv2-kit,rv2-shadcn,rv2-affect}/src`;
  - `crates/rv2-ui/tests`;
  - `docs/architecture/003-ui-semantic-isa.md`;
  - `docs/design-system/equivalents.md`;
  - `docs/specs/rv2-kit/`;
  - `crates/rv2-gallery/src/registry.rs`, parsed with `syn` for its `Entry`
    literals (slug, group, source, module path, spec). `rv2-isa` takes no
    dependency on the gallery crate.
  - the existing example sources: every `apps/*/src` and `apps/*/examples`.
- **Component fields added**, each `#[serde(default)]`:

  | Field | Value |
  |---|---|
  | `crate_name` | `rv2-ui`, `rv2-kit`, `rv2-shadcn`, `rv2-affect` |
  | `tier` | 1 (`rv2-ui`), 2 (`rv2-kit`), 3 (`rv2-shadcn`), 4 (`rv2-affect`) |
  | `key`, `path` | as above |
  | `root` | the module's root component when this one is a part, else `None` |
  | `group`, `slug`, `spec` | from the gallery entry for the component's module; `/components/<slug>` previews it |
  | `alternatives` | keys of the other components in its equivalents row |

  `in_isa` keeps its meaning: true only for `rv2-ui` instructions in the 003
  table.
- **Shape.** `Index` stays as it is: the `rv2-ui` index, with today's
  semantics.
  - `Index::build`, `search`, `component(name)` and `problems()` behave
    exactly as now, and the existing `tooling/isa/tests/index.rs` assertions
    (`in_isa == (module != "motion")`, the Sparkline ranking) run against it
    unchanged.
  - A new `Library` wraps it:

    ```rust
    pub struct Library {
        pub kit: Index,               // rv2-ui, today's semantics
        pub others: Vec<Component>,   // rv2-kit, rv2-shadcn, rv2-affect
        pub types: Vec<TypeDoc>,      // the other crates' operands, with crate_name
        pub equivalents: Vec<Row>,
        pub graph: Graph,
    }
    ```

    It is built by `Library::build(root, Mode)`, which calls `Index::build`
    first.
  - `Library::component(key)` takes a key and `Library::named(name)` takes a
    bare name. `Library::search` implements the ranking below; it does not
    filter on `in_isa`.
  - `find`, `show`, `list` and `related` call `Library`. `kit-index.*` is
    written from `kit`, and `library-index.json` from `others`, `types` and
    `equivalents`.
- **Intent.** An `rv2-ui` instruction's intent comes from the 003 table, as
  today. For every other component, the intent is the first sentence of its
  doc comment. If it has none, the intent falls back to its gallery entry's
  name and its spec's title.
  - `tooling/isa/undocumented-ratchet.txt` records, per crate, how many
    public components have no doc comment (measured at the first index build: rv2-kit 60, rv2-affect 58).
    The count may only fall, and `rv2-shadcn`'s is 0. `index --check`
    compares the measured count with the copy at the merge-base (as for the
    compose ratchet); with no base copy, the working-tree file is the limit.
- **Output files:**
  - `kit-index.json` and `kit-index.md` stay `rv2-ui` only, with the new
    fields filled.
  - `docs/design-system/library-index.json` holds the other three crates.
  - `docs/design-system/library/{rv2-kit,rv2-shadcn,rv2-affect}.md` gives each
    crate its own page.

  The binary embeds both JSON files and the graph. There is no size gate.
- **Lenient mode** (a fork): `crates/rv2-ui/src` is required. Each of the other
  crate directories is read when present and skipped when absent.
- **Search.** `find` keeps today's scoring per component. For a non-ISA
  component, the first doc sentence takes the place of the intent row, with
  the same weight as an ISA intent. The ranking runs in three steps:
  1. **Score.** Every component gets a score. Motion modules (UI9) are
     excluded unless `--all` is given, as today.
  2. **Group.** Each equivalents row that has a member with a positive score
     becomes a group, and the group's score is its best member's. A part counts
     towards its root's row.
  3. **Order.** Groups and ungrouped components are sorted by score,
     descending, with ties broken by tier, ascending. A group prints as its
     lowest-tier member, followed by the other members in tier order as
     alternatives.

  `--crate <name>` restricts the search to one crate, and `--flat` skips
  grouping. `Index::search` is untouched, so the existing
  `tooling/isa/tests/index.rs` assertions keep running against `Index`.
  New tests pin `Library::search`. One of them requires that the Sparkline
  query still ranks rv2-ui's `Sparkline` first.
- **`show <Name>`** picks the lowest-tier component with that name, and
  `show <crate>::<Name>` picks one exactly. Its output adds:
  - the crate, key and import path;
  - the `Cargo.toml` dependency line;
  - the theme component to render once: `Rv2Theme` for `rv2-affect` and
    `rv2-kit`, `ShadcnTheme` for `rv2-shadcn`, none for `rv2-ui`;
  - for `rv2-shadcn`, the class rule: app code passes unprefixed layout classes and never writes `sh:`;
  - the gallery URL, the parts and the alternatives.
- **`list`** prints the `rv2-ui` intents as today, then each other crate's
  roots by group.

### Equivalents and coverage

- `docs/design-system/equivalents.md` has one row per intent:
  `| intent | rv2-ui | rv2-kit | rv2-shadcn | rv2-affect |`. A cell holds zero
  or more root names, comma-separated, or `—`.
  - When the `rv2-ui` cell is filled, the intent text must equal that
    instruction's 003 intent, so the two tables share one vocabulary.
  - `Strict` mode fails when a name does not resolve to a root in that crate's
    column.
- It is hand-kept, because only a person can judge that two components serve
  the same job.
- Parts are never rows; they ride with their root.
- `tooling/isa/unmapped-ratchet.txt` records, per crate, how many roots appear
  in no row. The count may only fall, checked against the merge-base copy as
  for `undocumented-ratchet.txt`. The ADR's target is zero for every crate.
  Each crate's Markdown page lists its unmapped roots, so the remaining work is
  visible.

### The knowledge graph

- `rv2-isa index --write` writes `docs/design-system/kit-graph.json`.
  - Nodes: `component` (by key), `crate`, `intent`, `spec`, `group`.
  - Edges: `in_crate`, `in_group`, `part_of`, `specified_by`, `implements`
    (root → intent row) and `alternative_to` (roots that share a row).
  - Edges also include `composes`: A's source names B. A bare name resolves
    through the file's `use` items first, then to the same crate, and is
    dropped when it is still ambiguous. A test covers the 13 names that exist
    today in more than one crate.
- `rv2-isa related <Name|key>` prints a component's neighbours by edge kind: its
  parts, what it composes, what composes it and its alternatives. It reads the
  embedded graph outside a workspace, so it works in a bet repository too.
- The graph is node-link JSON under `docs/`. `graphify update` does not read
  it, but `graphify merge-graphs` folds it into `graphify-out/`, after which a
  `graphify query` reaches its component nodes. The CLI (`related`) is the
  supported path either way.

### Skills and docs

- `.claude/skills/rv2-isa/SKILL.md` (in this repo) covers the four crates, the
  tiers, `--crate`, `related`, the theme component each crate needs and the `sh:`
  rule. It states the selection rule: take the first answer unless its props
  cannot express the job, then its alternatives in order. A screen names
  components by key.
- `~/.claude/skills/bet-ritual/SKILL.md` stage 6 changes "the rv2 components by
  ISA name" to "by index key". Its loop becomes `find`, `show`, then `related`
  for a block.
- `~/.claude/skills/place-product-bets/references/rust-v2-starter.md` lists the
  four crates and states that a bet starts from the template's prebuilt
  pages. The gate lines both bet skills change are listed under "The SCREENS.md
  gate" below.
- These two skill files are local and unversioned: they are edited in place,
  and the pre-edit copies are kept until the PR merges.
- `CLAUDE.md`, `docs/README.md` and a new `docs/design-system/README.md` point
  to the library index, the equivalents table, the ratchets and the graph.

### Composition is enforced, not suggested

An index that agents may consult is not enough. On 2026-12-23, none of the 8
most recent rust-v2 bets mounted any `rv2-kit` or `rv2-affect` screen, block or
component in a product page:

- aplaceahead
- edit-scope-ledger-uk
- sponsor-ledger-uk
- ready-play-days
- signoff-cms
- huddleboard
- wolventech-property
- property-offer-evidence

None of them had a `docs/design/SCREENS.md`. Bet-ritual stage 6 never ran,
and nothing noticed. The mechanisms below make composition the default and
make its absence a gate failure. The template ships them and every fork
inherits them; existing forks get them through the retrofit.

#### Terms

- **The foundation is read from rust-v2, not from the fork.** The gate's
  inputs must not be editable by the code it judges.
  - **Which repository is rust-v2:** `git remote get-url origin`, normalised,
    equals `github.com/wolven-tech/rust-v2`, and `foundation.toml` is absent
    both at the root and at the merge-base with the default branch. There the
    Library is built from the working tree (Strict mode, reviewed in rust-v2's
    own PRs). The `foundation.toml` condition exists because a bet may keep
    rust-v2 as `origin` and push its product to a second remote
    (ready-play-days does): origin alone would hand such a bet the `gallery`
    waiver and the in-process gate.
  - **Any other repository is a fork** and must carry `foundation.toml`. A
    missing or unparsable one is a finding, so deleting it fails the gate;
    deleting it in a branch does not make the fork rust-v2, because the base
    copy still decides.
  - **`compose --report` in a fork refuses a ref from a remote whose URL is
    rust-v2**, and names the fork's other remotes, so an audit cannot describe
    the template while labelled as the bet.
  - **In a fork, xtask installs `rv2-isa` itself.** `cargo xtask compose` and
    `ci verify` run `cargo install --git https://github.com/wolven-tech/rust-v2
    --rev <foundation.toml commit> --locked rv2-isa --root target/rv2-isa`
    (cached by revision, S15) and run that binary with `--embedded`. Its index was built
    from rust-v2 at that commit, so the Library and the foundation crate list
    come from rust-v2, never from the fork's vendored `tooling/isa` or
    `crates/rv2-kit`. In a fork, `rv2-isa index --write` refuses.
  - A screen or block added to a fork's vendored copy of `crates/rv2-kit` is
    therefore not prebuilt, and its markup counts as product markup.
  - **Limit.** A fork's own `tooling/xtask` and `.husky/pre-push` are still
    files the fork can edit. An agent that deletes or rewrites them disables
    the gate. That change shows in the PR diff, and the retrofit audit (run
    from rust-v2 against the fork's `origin/<default>`) reports it as a
    missing check. The gate stops drift and casual gaming, not a deliberate
    edit of the enforcement code.
- **Prebuilt.** A Library component that is the root of a module whose
  gallery group is `Screens` or `Blocks`. `find` and `show` say when a hit is
  prebuilt. That covers the rv2-kit screens and
  blocks, the rv2-shadcn blocks, and rv2-affect's two blocks (`LogoMarquee`,
  `TestimonialWall`).
  - `Agents`, `Components`, `Illustrations` and `Motion` are not prebuilt.
  - A part never counts on its own. A block's sub-components under
    `src/blocks/<slug>/` are roots of their own modules (`login_form::LoginForm`)
    with no gallery entry, so their group is empty and they are not prebuilt.
- **Product sources.** Every workspace member that is not a foundation crate
  by the rule above, read as one tree. This is decided by the foundation
  crate list, not by name, so `crates/rv2-hiring` in aplaceahead is product.
- **App.** A crate under `apps/` whose `Cargo.toml` depends on `dioxus`.
  `apps/api` (Axum) and ready-play-days's `apps/edge` are not apps for this
  gate.
- **Routed pages.** The check parses each app's `#[derive(Routable)]` enum:
  - **Page.** A `#[route("/p")]` variant names the same-named component;
    `#[route("/p", Comp)]` names `Comp`.
  - **Path.** `#[nest("/x")]` prefixes the paths until `#[end_nest]`, and
    `#[child]` recurses into the nested enum.
  - **Not pages.** `#[layout]` components are not pages, and `#[redirect]`
    entries are not pages.
  - **Path form.** Paths compare as declared strings (`/posts/:id`,
    `/:..segments`).
  - **Apps without a router.** An app with no `Routable` enum has one page:
    the component passed to `dioxus::launch` (or `LaunchBuilder…launch`) in
    its `main.rs`, at route `/`. When no launch call is found, the app is
    reported as `no router` and fails.
- **A page's closure.** The page component, together with every
  product-source component its body names, transitively. Names resolve
  through the crate's module tree, including `pub(crate) use` and `pub use`
  re-exports.
- **Chrome is excluded.** A component reached by at least two pages and by at
  least half of an app's pages is chrome (for example apps/web's `Page`, which
  wraps `Shell`). Chrome, layouts and everything only they reach are dropped
  from every closure. A shared shell therefore cannot satisfy the gate for
  every page.
- **Direct mount.** A prebuilt root counts for a page only when it is named in
  the page component's own body or in a product component that body names
  directly (depth at most 1 after chrome is removed). One small block buried in
  a footer helper does not pass a hand-rolled page.
- **Raw elements.** Inside each `rsx!` invocation, parsed as a token stream, a
  raw element is a lowercase identifier followed by a brace group (`div {`,
  `span {`, `section {`). Comments and string literals cannot match.

#### `rv2-isa compose --check`: the composition gate

A page passes when all three hold:

1. Its closure directly mounts at least one prebuilt root.
2. Its raw-element count, excluding chrome and prebuilt internals, is within
   its limit. A page listed in the ratchet may not exceed its listed count. A
   page not listed may not exceed `NEW_PAGE_RAW_LIMIT = 40`.
3. It appears in `docs/design/SCREENS.md`, and the row's prebuilt keys are
   among the roots the page actually mounts.

A page listed in the ratchet skips condition 1 and needs no SCREENS.md row,
so an older fork can adopt the gate before every page is fixed; it is still
held to its listed raw count. A waived page is checked only against its
waiver's condition, and its row, when present, must say `waived: <kind>`.

**Waivers are a closed set, and each kind is checked mechanically.** A route
line, or the line directly above it, may carry `isa-compose-ok: <kind> <why>`.
A waiver is valid only when its kind's condition holds:

| Kind | Condition the check verifies |
|---|---|
| `not-found` | the route is the enum's catch-all (`/:..segments`) |
| `auth-callback` | the path's last static segment is `callback`, `oauth` or `verify`, and the closure has at most 10 raw elements |
| `legal` | the path is `/terms`, `/privacy`, `/cookies` or under `/legal/`, and the closure mounts no interactive rv2 component and no raw `form`, `button` or `input` |
| `gallery` | the repository is rust-v2 (Terms: origin and no `foundation.toml`) and the app is `apps/web` |

- Any other kind, or a kind whose condition fails, is a finding.
- A valid waiver passes on a new route too: waivers are validated, not
  ratcheted. A product page cannot be labelled `legal` unless it is a static
  terms page at a legal path.

**The ratchet, `.rv2/compose-ratchet.toml`**, lists the routes that currently
fail, by name, and each page's raw-element count. It is compared against its
copy at the base commit:

- **Base.** `git merge-base HEAD <default>`.
  - `<default>` is `git symbolic-ref refs/remotes/origin/HEAD`, else
    `origin/main`, else local `main`.
  - With none of these, the check fails closed and names what it looked for.
- **Allowed:** removing a failing route, lowering a count.
- **Refused:** adding a failing route, raising a count, or deleting the file
  when the base holds it. Each is a finding; the base copy is what is
  compared, so a working-tree edit cannot raise a limit.
- **New bets start with an empty ratchet.** The template ships
  `.rv2/compose-ratchet.toml` with no entries. Every fork made from it
  therefore has the file from its first commit, and every page must pass.
  rust-v2's own starter passes, so the file stays empty there.
- **Bootstrap only for older forks.** `rv2-isa compose --write-ratchet`
  creates the file only when both hold:
  - `git log --all -- .rv2/compose-ratchet.toml` is empty;
  - the base copy of `foundation.toml` (at the merge-base, as for the ratchet)
    is absent or has `contract_version` below `GATE_CONTRACT = 3`, a constant
    in `rv2-isa`.

  The bet skill creates new bets with `contract_version = 3`
  (`rust-v2-starter.md`, S8), and the retrofit's adoption PR is what raises a
  pre-gate fork to 3. So a new bet can never bootstrap, and a retrofitted fork
  can bootstrap only in the PR that adopts the gate. No commit SHA is involved:
  a binary cannot know its own commit, and a rebase merge rewrites SHAs.

  Otherwise it refuses.
  - Until the bootstrapped file reaches the base, `--check` compares against
    the working-tree copy and prints `bootstrap ratchet` with its entries, so
    the adoption PR shows them for review. It does so only where the fork may
    bootstrap (no history of the file reachable from the base, base
    `contract_version` below 3); anywhere else, every entry in a
    working-tree file the base lacks is a finding, so a hand-written file
    cannot set limits.
  - A routed fork with no file and no history of one fails `--check`. For a
    pre-gate fork, the failure tells it to bootstrap; for any other fork, it
    tells it to restore the template's empty file.

**Where it runs.**
- `cargo xtask ci verify` runs `compose --check` and `screens --check`, and
  forks inherit it with xtask.
- `cargo xtask compose` runs just those two, in seconds.
- The template ships `.husky/pre-push` running `cargo xtask compose`. On this
  machine the global `core.hooksPath` hook hands pre-push to a repository's
  `.husky/pre-push` when it exists, so the gate runs on every push with no git
  configuration change.
- A finding names the app, route, page component, the failed condition and
  the top three prebuilt candidates from `Library::search` on the page's doc
  sentence, its route's static segments and the words of its component name.

#### `rv2-isa screens --check`: the SCREENS.md gate

`docs/design/SCREENS.md` is **required**:

- `compose --check` fails when it is absent and the repository has a routed
  app.
- Deleting it therefore fails the gate rather than turning it off.

The template's column "Kit components (ISA names)" becomes "Index keys", and
`~/.claude/skills/bet-ritual/assets/SCREENS.md` changes to match.

**Per row:**

- every key resolves through `Library::component` or `Library::named`;
- the Surface column names an app by its directory under `apps/` (`web`,
  `app`, `hiring`, …) or a mobile surface (`iOS`, `Android`); for an app, the
  row's route exists among that app's pages;
- the row carries at least one prebuilt key, or exactly the page's waiver
  (`waived: <kind>`).

There is no other escape.

`screens --check --plan` is the row-level half alone: it checks key
resolution and the prebuilt rule, and skips route existence, so stage 6 can
pass it before any page exists.

Two skill gate lines change:

- **bet-ritual stage 6** ("Gate:" line): requires `rv2-isa screens --check
  --plan`.
- **bet-ritual stage 7** ("Gate:" line): requires `cargo xtask ci verify`
  green per slice, which includes the full `compose --check` and `screens
  --check`. So does `place-product-bets/references/rust-v2-starter.md` before
  any PR.

#### The visual starter

The rust-v2 template's own pages pass the gate. A fork therefore starts from
prebuilt pages rather than from blank markup:

- **Dependencies and theme.** `apps/app` and `apps/web` depend on `rv2-kit`
  and `rv2-shadcn`, and render `Rv2Theme` and `ShadcnTheme` once at the root.
- **`apps/app`:**
  - `Shell` stays the auth gate and gains no chrome;
  - `Dashboard` mounts `dashboard-01`'s root, which brings its own sidebar;
  - `Login` mounts a `login-0N` root wired to the existing sign-in handler;
  - `Posts`, `PostDetail` and `Runway` each mount a prebuilt root chosen in
    Plan with `Library::search`.
- **Form blocks are controlled.** Each login and signup root takes field
  values, an `on_submit: EventHandler<…Form>`, `error: Option<String>` and
  `busy: bool`. The page owns the state and the call, as `views.rs`' current
  `Login` does.
- **`apps/web`:**
  - `/` mounts rv2-affect's `LogoMarquee` and rv2-kit's `IntegrationArcFlow`,
    and `/about` mounts rv2-kit's `ExpandablePanelStrip`;
  - `/kit`, `/components`, `/components/:slug` and `/a2ui` are waived as
    `gallery`, and `/motion` and the catch-all as `gallery` and `not-found`.
- **SCREENS.md.** `docs/design/SCREENS.md` ships with a row per route, and
  both checks pass on the template.
- **Browser check.** The starter is checked in a browser (CLAUDE.md, "if you
  change a view, open it"):
  - logged out, `/` redirects to `/login`;
  - login submits through the real handler and lands on `/`;
  - every app route renders its prebuilt root;
  - the web routes render their blocks.

#### Retrofit

The existing bets do not have the gate, and some lack the crates, so the
retrofit runs in two stages.

**1. Audit.** `rv2-isa compose --report <repo> [--rev <ref>]` runs read-only
against a bet repository. `--rev` defaults to the repository's default branch,
resolved as for the ratchet base. In a fork it refuses a ref on a remote whose
URL is rust-v2 and names the other remotes, so a bet that keeps rust-v2 as
`origin` is audited at its product remote (`--rev ready-play-days/main`).

- **Which code it reads.** It reads the tree at `<ref>` through `git
  ls-tree` and `git show <ref>:<path>`, never the working tree, so a stale or
  dirty checkout cannot skew it.
  - The flow first fetches each bet's product remote (S13), then reports at
    that remote's default branch: `origin/<default>`, or the product remote
    where `origin` is rust-v2 itself.
  - Every report row records the ref and its SHA.
- It parses the bet's product sources with the same rules.
- Per routed page it prints the closure, the prebuilt count, the raw-element
  count, and the top three candidates from rust-v2's Library at the SHA the
  binary embeds.
- An app with no router prints as `no router`.
- The flow runs it over the 8 bets' main checkouts:
  - `sponsor-ledger-uk`, `edit-scope-ledger-uk` and `wolventech-property`,
    rather than their `-uk-park` and `-site` worktrees;
  - the other five by their own names.

  It commits the result as
  `docs/reports/2026-12-23-bet-composition-audit.md`, indexed in
  `docs/README.md`.
- The document says, per bet, which foundation crates and tools the bet lacks
  at that SHA (rv2-kit, rv2-affect, rv2-shadcn, `tooling/isa`, the compose
  checks, `.husky/pre-push`). The tool computes this list; it is not written by
  hand.

**2. Beads.** These go in each bet's Chronis store, from its main checkout.

- One "sync rust-v2 foundation" bead brings in the missing crates,
  `tooling/isa` and xtask's compose and screens checks. Its first criterion
  is the founder's authorisation that
  `place-product-bets/references/rust-v2-starter.md` requires for migrating an
  existing repository.
- Then one "adopt `<key>` on `<route>`" bead per failing page, blocked by the
  sync bead.
- Every title is prefixed with the bet's repository name. ready-play-days's
  `.chronis` is a link to the shared `founder-mode/.chronis`, so its beads
  land in that store, distinguished by the prefix.
- No bet code changes in this flow.

## Semantic ISA

The components' runtime side effects stay in the browser. Every tooling side
effect is local except one download that already exists.

| # | Side effect | Where | Reversible |
|---|---|---|---|
| S1 | write the 7 index files: `kit-index.{md,json}`, `library-index.json`, `library/{rv2-kit,rv2-shadcn,rv2-affect}.md`, `kit-graph.json` under `docs/design-system/` | `rv2-isa index --write` (`sync`) | yes: regenerated, in git |
| S2 | write `crates/rv2-shadcn/assets/{shadcn,shadcn-base}.css` | `cargo xtask styles` | yes: regenerated, in git |
| S3 | network: download the Tailwind v4.3.3 binary from GitHub releases on first use (existing; the new crate target reuses it) | `styles.rs` `ensure_tailwind` | yes: cached file under the target dir |
| S4 | browser cookie write `sidebar_state=<bool>; path=/; max-age=604800` | `SidebarProvider` with `persist: true` (default `false`) | yes: expires; user-clearable |
| S5 | browser cookie read of `sidebar_state` on mount | `SidebarProvider` with `persist: true` | n/a (read) |
| S6 | global `keydown` listener (Cmd/Ctrl+B toggles the sidebar), `matchMedia` change listener, scroll and resize listeners, window `pointerdown` listener (outside press closes an overlay) | Sidebar, mobile hook, positioned overlays | yes: removed on unmount |
| S7 | timers | Sonner toasts, Tooltip and HoverCard delays | yes: cleared on unmount or dismiss |
| S8 | edit three skill files under `~/.claude/skills/`: bet-ritual `SKILL.md` and `assets/SCREENS.md`, place-product-bets `references/rust-v2-starter.md` | the author, by hand | yes: pre-edit copies kept; unversioned |
| S9 | write `.rv2/compose-ratchet.toml` (first time only) | `rv2-isa compose --write-ratchet` | yes: in git |
| S10 | read other repositories' product sources (`apps/*/src`, non-`rv2-*` `crates/*/src`) | `rv2-isa compose --report <repo>` | n/a (read-only) |
| S11 | create beads in other repositories' Chronis stores, including the shared `founder-mode/.chronis` | the author, `cn task create` in each bet's main checkout | partly: a task can be closed, but Chronis events are immutable and a `cn sync` would copy them to a remote Core; none is run |
| S12 | write `docs/reports/2026-12-23-bet-composition-audit.md` and its `docs/README.md` line | the author, from `--report` output | yes: in git, through the PR |
| S13 | `git fetch <product remote>` in each of the 8 bet repositories (network; updates remote-tracking refs only) | the author, before `--report` | yes: no local branch or working tree changes |
| S14 | ship `.husky/pre-push`, which runs `cargo xtask compose` on every push in the template and its forks | the author; executed by git through the global hook | yes: in git |
| S15 | network and file write: `cargo install --git …/rust-v2 --rev <foundation.toml commit> rv2-isa --root target/rv2-isa` in a fork, once per revision | `cargo xtask compose` / `ci verify` in forks | yes: a rebuildable directory under `target/` |

Instructions, in the five cores:

| Core | Instruction | Governance | Binding |
|---|---|---|---|
| read | `Library::build(root, Mode)`, calling `Index::build` | reads only the sources listed under "Sources read" | in: workspace path, `Mode`; out: `Library` (closed serde struct holding `Index`, components, types, equivalents and `Graph`) |
| transform | `Equivalents::parse(&str)` | refuses unknown or non-root names in `Strict` | in: Markdown table text; out: `Vec<Row { intent: String, cells: [Vec<String>; 4] }>` |
| write | `sync(root, write)` | writes only the 7 constant paths of S1, joined to `root` | in: `Library`; out: the paths changed |
| check | `index --check`, style freshness, the three ratchets | fail on any byte difference or a rising count | in: committed files; out: pass, or the stale paths and counts |
| check | `compose --check`, `screens --check` | fail on a page that breaks a condition, a ratchet entry added or count raised against the merge-base copy, an unresolved key, a missing row or a missing SCREENS.md | in: workspace path; out: pass, or findings with candidates |
| write | `compose --write-ratchet` | refuses unless the file never existed in history and the base `foundation.toml` is absent or has `contract_version` < 3 | in: workspace path; out: `.rv2/compose-ratchet.toml` |
| read | `compose --report <repo>` | opens files only under `<repo>`'s product sources; writes nothing | in: a repository path; out: report rows on stdout |
| write | the audit document and the bet beads (by hand, from the report) | escaped and pattern-checked values only (S11, S12 below) | in: report rows; out: one Markdown file, one `cn` task per row |
| render | `rv2_shadcn::*` components | DOM, in-tree UI state, and S4–S7 only | typed `Props` per component |

Taint:
- Sources: repository files; the hand-kept equivalents table; the downloaded
  Tailwind binary; user input typed into components; the `sidebar_state`
  cookie, which the user or another page can set; other repositories' source
  files read by `--report` (route strings, component and module names).
- Sinks: the S1, S2 and S9 writes; executing the S3 binary; the S4 cookie
  write; the DOM; the S11 bead titles and descriptions; the S12 audit
  document.

VERIFY before each sink:
- **S1:** `sync` refuses a `root` that lacks `crates/rv2-ui/src/lib.rs`, and
  this holds for `--root` too, which skips `workspace_with_kit()`. It writes
  only the constant relative paths. In `Strict`, every equivalents name must
  resolve to a root in its column.
- **S2:** the output paths are constants. The run is bounded by
  `process::step_deadline()`.
- **S3:** before the binary first runs, `ensure_tailwind` checks its SHA-256
  against a per-platform digest pinned in `styles.rs` for v4.3.3, and deletes
  the file on a mismatch. It covers the apps' targets too.
- **S4:** the value written is one of two literals, `true` or `false`, from a
  `bool`. The name, path and max-age are constants.
- **S5:** the value read is parsed as exactly `true` or `false`. Anything else
  counts as absent, and the default applies.
- **S6, S7:** every listener and timer handle is stored in the component's
  state and released in `use_drop`. A component test mounts and unmounts each
  component and asserts the handle count returns to zero, using a native-target
  counter in `dom.rs`.
- **DOM:** user input reaches the DOM only as Dioxus text nodes or attribute
  values. An `xtask` scan fails on `dangerous_inner_html` in
  `crates/rv2-shadcn`.
- **Chart style:** each series key that becomes a `--color-<key>` property
  must match `[a-z0-9-]+`, and each colour value must be one of:
  - `var(--<name>)` with `<name>` matching `[a-z0-9-]+`;
  - `#` followed by 3, 4, 6 or 8 hex digits;
  - `oklch(…)`, `rgb(…)` or `hsl(…)`, with digits, spaces, `.`, `%` and `/`
    inside the parentheses.

  Anything else, `url(` included, is dropped with the series rendered in
  `--sh-color-chart-1`. This keeps "the components fetch nothing" true. The
  check is a tested pure function.
- **S8:** a pre-edit copy of each skill file is saved under the flow's scratch
  directory. The PR body carries each file's diff against its copy, so the
  unversioned edit is reviewed with the PR.
- **S9:** the ratchet path is a constant relative to the root found as for
  S1. `--write-ratchet` refuses unless the file never existed in history and
  the base `foundation.toml` is absent or below `GATE_CONTRACT`, so it cannot reset limits
  and is never available to a fork made from the current template. Once the
  file is in the base, `--check` reads limits only from the base copy, so a
  working-tree edit can lower a limit but never raise one.
- **S15:** the URL is a constant and the revision is the parsed 40-hex
  `commit` from `foundation.toml`; anything else is a finding. The install
  runs `--locked`, under `run_with_deadline(INSTALL_DEADLINE)` (300 s, capped by
  the step deadline) and, where `cos` exists, under `cos lock run`; a cached
  binary is reused when `target/rv2-isa/.rev` equals the revision.
- **S10:** `--report` canonicalises `<repo>` and opens only files beneath its
  product sources. It follows no symlink out of `<repo>` and has no write path
  in its code; a test asserts that the report module contains no `fs::write`,
  `File::create` or `OpenOptions`.
- **S11:**
  - A row is used only when its route matches `[A-Za-z0-9_/:.\-]+` and its
    key matches `[A-Za-z0-9_:\-]+`; any other row is left out and listed in
    the audit document as skipped, with the reason.
  - Before creating, the author lists the target store's tasks with
    `cn list --toon --all` and skips any title that already exists (titles
    carry the repository prefix), so a rerun creates nothing new.
  - The command runs from the bet's main checkout (`git rev-parse
    --git-common-dir` equals `--git-dir`).
  - `cn sync` is not run.
- **S12:** values from the report are written into Markdown table cells with
  `|` and backticks escaped and newlines removed. The document is reviewed in
  the PR like any other file.
- **S13:** the fetch runs only in the 8 repositories named above, against
  the product remote audited (`origin`, or the bet's own remote where `origin`
  is rust-v2). It is run under
  `timeout 300`, and no other git command that writes is run there.
- **S14:** the hook runs one fixed command, under `timeout -k 15 300`, as
  every gate does. It passes no arguments from git's stdin to that command.

Violations:
- A stale index, graph or stylesheet, or a ratchet count that rose, fails
  `cargo xtask ci verify` and names the path or the count. Recovery:
  `rv2-isa index --write`, `cargo xtask styles`, or add the doc comment or
  equivalents row.
- An unresolved equivalents name fails `index --write` and names the row.
  Recovery: fix the row.
- A Tailwind binary whose digest does not match is deleted, and the command
  fails, naming the expected and actual digest. Recovery: retry the download,
  or update the pin together with the version.
- A malformed `sidebar_state` cookie is ignored, and the default state applies.
- `cargo xtask ci verify` fails, naming the app, route, page, the failed
  condition and the top three candidates, when any of these holds:
  - a page breaks a composition condition;
  - a ratchet entry is added or a count raised;
  - a waiver uses an unknown kind or fails its kind's condition;
  - SCREENS.md is missing, holds an unresolved key, or has a row that
    disagrees with the code;
  - the ratchet file is deleted while the base holds it, or no base can be
    found.

  Recovery: compose a candidate, or waive a page whose kind's condition
  actually holds.
- `--write-ratchet` refuses when the file appears anywhere in the
  repository's history ("exists in this repository's history; restore it"),
  and otherwise when the base `foundation.toml` has `contract_version` 3 or
  more.
- `--report` on a path that is not a repository, or that has no product
  sources, exits non-zero and names the path. The audit document lists such a
  bet as `not audited: <reason>`.
- A bead creation that fails, or a title already present, is listed in the
  audit document's beads table, with the reason against the row.

## Alternatives

- **Vendor DioxusLabs/components.** It is shadcn-styled and MIT/Apache. Its
  `main` targets Dioxus `0.8.0-alpha.4`, it has no tags, and it has 43 items and
  no blocks. Pinning a pre-0.8 commit would freeze a snapshot nobody maintains.
- **A git dependency on DioxusLabs crates.** Blocked until this repo moves to
  Dioxus 0.8.
- **Unprefixed shadcn classes, with theme variables scoped to a subtree.** The
  utility selectors would be the same in two sheets. rv2-ui components nested
  inside a shadcn subtree would then pick up shadcn's `--color-accent`, so the
  focus ring would repaint. The prefix removes the collision at the cost of one
  mechanical rule.
- **Per-component CSS, as in `rv2-affect`.** It drops shadcn's class strings,
  which are the form agents already know.
- **One flat ranking.** It leaves agents choosing among three `Button`s on
  every call. `--flat` is still available.
- **An MCP server over the index.** The CLI and the committed JSON serve the
  same lookups with no process to run. Not built.
- **Loading components into a Prime store.** That is a second store to keep in
  step. The generated graph cannot drift without failing the gate.

## Security and privacy

The tooling reads repository files and writes only the paths in S1 and S2. The
only network access is the existing Tailwind download, which is now verified by
digest. The components fetch nothing.

The one stored value is the opt-in `sidebar_state` cookie. It holds a boolean,
carries no personal data, and is never sent anywhere by this code. As a
first-party cookie, the browser does send it with requests to the page's own
origin. A bet that turns on `persist` lists the cookie in its consent copy.

The shadcn, lucide, tabler and tw-animate-css sources are MIT or ISC, read from
the public repositories at pinned versions, and their notices ship with the
crate.

## Consequences

- Easy: one ranked answer per intent across four crates. A bet screen can start
  from a shadcn block, and an agent can walk from that block to its parts.
- Easy: a shadcn snippet maps to RSX one component for one component, its variants as props.
- Hard: some intents (button, dialog, select) have up to four implementations.
  The tiers and the equivalents table say which is the default; they do not
  remove the duplicates.
- Hard: moving to a later shadcn commit is a manual re-port of each changed
  file. `git diff b37b8de..<new> -- apps/v4/registry/new-york-v4` is the work
  list.
- The `rv2-isa` binary grows by the embedded JSON.
- Rules out: styling `rv2-shadcn` from an app's own Tailwind build, and
  unprefixed shadcn classes in this crate.
