# Independent review of the A2UI collection

**PASS · CLAIMS HOLD** for the staged Chrome journey and shared renderer. Reviewed [design](2026-12-05-a2ui-collection-design.md) against `cb227a6..08d576d` before proof files. All six prove-it lenses ran sequentially. No blocking finding survived.

## Claims and scope

The public collection exposes the released catalog, limits edits and calculations to the current preview, and serves reviewed artwork. Shared rendering borrows the model and retains the default field write path. Supporting changes cover kit navigation, page titles, generated indexes, review tooling and CI. The `.allstack/` ignore is unrelated to those claims.

## VERIFY BY HAND

Zero outstanding code claims. Two routine checks extend coverage beyond Chrome and the renderer tests.

1. Serve the hydrated release with `python3 -m http.server --directory .fly-artifacts/web`. Open `/a2ui/` with VoiceOver and Safari. Submit 12, then 0, then 12. Listen for one result per valid submission and one correction for the invalid entry. Resize with focus on each picker and then on the field. Only picker focus should transfer. Automated accessibility checks do not hear announcements.
2. With the API running, use `dx serve --package app --platform web`, sign in and open `/runway`. Submit cash 120 with monthly burn 10, then 20. Check the action payloads in Network and expect 12 then 6 months. The public sample uses no authenticated transport.

## Attacks tried

| Effect | Guard | Evidence |
|---|---|---|
| Release files and image requests | [Artwork staging](../../tooling/xtask/src/collection_art.rs) checks source digest, catalog coverage, crop bounds, dimensions and size. After pruning, it requires one regular file per stem. Only an exact [encoder digest and stem](../../tooling/xtask/src/collection-dx.sha256) permits substitution. It hashes the copied release bytes again. | [Tests](../../tooling/xtask/tests/collection_art.rs) reject missing, duplicate and swapped images. The 26 source files total 83,084 bytes. Local Dioxus output matched the 26 encoder pins. Chrome decoded both densities and retained an 80 px square with images blocked. |
| Preview replacement and DOM | [Validation](../../apps/web/src/collection/model.rs) applies the batch to a fresh store and checks root traversal and selected type. [Selection](../../apps/web/src/collection/mod.rs) publishes only on success and keys the preview by generation. | [Model tests](../../apps/web/tests/collection.rs) reject an unknown name and an incomplete tree. [Chrome](../../apps/web/tests/collection.browser.cjs) checks JSONL, literal markup, one preview, reset and navigation from the kit. |
| Draft writes and local calculation | `Preview::edit` checks generation, field and path before clearing the calculation. It refuses drafts above 128 bytes. `submit` checks source, action, sole context key and current draft before accepting ASCII digits from 1 to 999. | Model tests cover forged edits and actions. Chrome checks repeated oversized edits, correction, 12 → 24 sheets and invalidation on 12 → 13 → 12. |
| Renderer and callbacks | [NodeView](../../crates/rv2-a2ui-dioxus/src/lib.rs) borrows node and model, reads current context on activation and delegates edits only when the host opts in. | Eight [renderer tests](../../crates/rv2-a2ui-dioxus/tests/render.rs) passed, including default writes for both fields. Supplied release binaries emitted identical 5,960-byte HTML for 128 leaves and 256 KiB of unused data. Ten warm renders had medians of 2.611 ms before and 1.012 ms after. |

## Coverage and self-audit

[Chrome run 47520839929](https://github.com/wolven-tech/rust-v2/actions/runs/47520839929) staged five hydrated routes. The checkout merge `96206c0` and reviewed head share tree `44615a61`. Chrome 158 with axe passed 13 entries at three widths in both themes. At 390 × 844 the Calculate control ended at 493 px. With images enabled then blocked, measured shift was zero in both runs and median click-to-DOM-mutation latency was 0.8 and 0.7 ms. These are lab observations. They exclude paint, production traffic and actual screen-reader speech.

Raw instructions, unordered asset matching and stale-edit test gaps were resolved. ISA scanned 35 files and the kit index matched. Twelve catalog and three released-schema tests passed in existing binaries. The [Chrome trigger](https://github.com/wolven-tech/rust-v2/blob/c3d76acd7071b96d4aef5bfb4afc6cab1266f0b1/.github/workflows/collection.yml) includes shared UI, staging, artwork and lock changes. GitHub reported `main` unprotected with no active branch rules. Check [workspace CI](https://github.com/wolven-tech/rust-v2/actions/runs/47520839930) separately. This review ran no build and makes no deployment claim.
