# Design system

Four UI crates, one index over them, and two gates that make product pages
use it. Decisions in
[ADR 006](../architecture/006-rv2-shadcn-and-library-index.md); the rv2-ui
instruction set itself is [ADR 003](../architecture/003-ui-semantic-isa.md).

## The crates

| Tier | Crate | What it holds | Theme to render once |
|---|---|---|---|
| 1 | `rv2-ui` | the instruction set: closed components, operands and colour registers | none |
| 2 | `rv2-kit` | clean-room screens, blocks, agent surfaces and components | `Rv2Theme` |
| 3 | `rv2-shadcn` | shadcn/ui new-york-v4 (b37b8de) ported to Dioxus: components and the login, signup, sidebar and dashboard-01 blocks | `rv2_shadcn::ShadcnTheme` |
| 4 | `rv2-affect` | affectUI ports (MIT) and the shared primitives | `Rv2Theme` |

When two crates serve the same job, `rv2-isa find` answers with the lowest
tier and lists the rest as alternatives. App code never writes `sh:` classes;
rv2-shadcn's variants are props, and `class` carries unprefixed layout only.

## The loop

Run from the workspace root (`cargo run -p rv2-isa -- …`), or install the
binary (`.claude/skills/rv2-isa/SKILL.md`):

1. `rv2-isa find "<what the page must do>"` — one answer per equivalents row,
   best first, each with its key, gallery path and alternatives.
   `--crate rv2-shadcn` keeps one crate; `--flat` drops the grouping.
2. `rv2-isa show <Name|key>` — props, import, `Cargo.toml` line, the theme to
   render, the gallery path and the alternatives. A bare name picks the lowest
   tier; a key (`rv2-shadcn::blocks::login_01::Login01`) picks exactly.
3. `rv2-isa related <Name|key>` — its parts, what it composes, what composes
   it and its alternatives, from the graph.
4. Mount a prebuilt screen or block per page, then run the gates below.

`rv2-isa list` prints every intent and each crate's roots by group.

## Generated files

`rv2-isa index --write` regenerates them; `index --check`, in `cargo xtask ci
verify`, fails when one is stale.

- [`kit-index.md`](kit-index.md) and [`kit-index.json`](kit-index.json) —
  every rv2-ui instruction by intent.
- [`library-index.json`](library-index.json) and [`library/`](library/) — one
  page per crate: every public component with its key, group, props and
  gallery slug. A page covers one crate, so it does not repeat the tier.
- [`kit-graph.json`](kit-graph.json) — nodes for crates, groups, components,
  intents and specs; edges such as `part_of`, `composes` and `alternative_to`. `rv2-isa
  related` reads it, and `graphify merge-graphs` folds it into a repository's
  knowledge graph.

The same three JSON files are built into the `rv2-isa` binary, so `find`,
`show` and `related` work outside a workspace and with `--embedded`.

## Hand-kept files and their ratchets

- [`equivalents.md`](equivalents.md) — one row per intent, the component that
  serves it in each crate. Only a person can judge that two components do the
  same job, so it is not generated. `index --check` refuses an unknown name or
  a part.
- `tooling/isa/unmapped-ratchet.txt` — per crate, the roots no row names yet.
  rv2-shadcn is at 0; the others may only go down.
- `tooling/isa/undocumented-ratchet.txt` — per crate, the public components
  without a doc comment. It may only go down.

## The composition gates

`cargo xtask compose` runs both in seconds. `cargo xtask ci verify` and
`.husky/pre-push` run it. Git runs `.husky/pre-push` only when it is the hook
path: on a machine without a global hook that hands over to it, set
`git config core.hooksPath .husky` once per clone.

- **`rv2-isa compose --check`.** Every routed page in `apps/*` mounts a
  prebuilt root in its own body or one component below it. Shared chrome
  does not count. A page holds at most 40 raw elements, or its count in
  `.rv2/compose-ratchet.toml`. Waivers are a closed set, written
  `isa-compose-ok: <kind> <why>` on the route; the kinds and the condition
  each must meet are the waiver table in ADR 006 ("`rv2-isa compose
  --check`").
- **`rv2-isa screens --check [--plan]`.** `docs/design/SCREENS.md` has a row
  for every page that is neither waived nor listed in the ratchet; every
  Index key resolves; each row carries a prebuilt key or `waived: <kind>`.
  `--plan` skips the route-exists check, so it passes before any code exists.
- **Prebuilt** means the root of a module whose gallery group is `Screens` or
  `Blocks`. `find` and `show` mark it. A block's sub-components
  (`login_01::login_form::LoginForm`) are roots of their own modules with no
  gallery group, so they are not prebuilt.
- **`.rv2/compose-ratchet.toml`** is compared against its copy at the
  merge-base with the default branch: entries may be removed or lowered,
  never added or raised. The template ships it empty.
- **Forks** carry `foundation.toml`. There, xtask installs `rv2-isa` at the
  foundation commit into `target/rv2-isa` and runs it with `--embedded`, so a
  fork's own edits cannot loosen its gate.

`rv2-isa compose --report <repo> [--rev REF]` runs the same rules read-only
over another repository at a ref (default: its default branch), for audits
such as [the bet composition audit](../reports/2026-12-23-bet-composition-audit.md).

## SCREENS.md format

`screens --check` reads the first Markdown table whose header has `Surface`,
`Route` and `Index keys` columns; other columns are free. Per row:

- **Surface** is an app's directory under `apps/` (`app`, `web`; a Dioxus
  mobile app under `apps/mobile` is `mobile`), or `iOS` / `Android` for a
  native screen, whose route is not checked against code.
- **Route** is the path as declared in the `Routable` enum (`/posts/:id`),
  optionally in backticks.
- **Index keys** is comma-separated. Each resolves as a key
  (`rv2-kit::screens::workspace_frame_inset::WorkspaceFrame`), a bare name or
  `<crate>::<Name>`; or the cell is exactly `waived: <kind>`.

## The gate in a fork

1. `foundation.toml` at the fork's root:

   ```toml
   [foundation]
   commit = "<40 lowercase hex: the rust-v2 commit the fork was made from>"
   contract_version = 3
   ```

   Deleting it is a finding, and a branch that deletes it is still a fork,
   because the merge-base copy decides.
2. `cargo xtask compose` (and `ci verify`) installs `rv2-isa` at that commit
   with `cargo install --locked` into `target/rv2-isa`, once per revision
   (`target/rv2-isa/.rev` records it). The first run compiles rv2-isa; later
   runs reuse the binary. It then runs that binary with
   `--embedded`, so the fork's own `tooling/isa` and vendored crates are not
   read.
3. `rv2-isa index --write` refuses in a fork: the index belongs to rust-v2.
4. Set `git config core.hooksPath .husky` in each clone unless a global hook
   hands over to `.husky/pre-push`.

**Removing the gallery from a fork's `apps/web`.** The `gallery` waiver is
valid only in rust-v2, so a fork either removes those routes or makes them
pass. To remove them: delete the `Motion`, `Kit`, `Collection`,
`ComponentsIndex` and `ComponentDetail` variants from
`apps/web/src/router.rs`, their page modules, their SCREENS.md rows, and the
`rv2-gallery` dependency in `apps/web/Cargo.toml`.

## Other pages here

- [Shared field and action contracts](field-and-action-contracts.md)
- [rv2-kit tokens](rv2-kit-tokens.md)
- [Product-shell patterns](product-shell.md)
- [Shared consent footer](consent-footer.md)
