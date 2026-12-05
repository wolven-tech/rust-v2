# A2UI collection implementation plan

[Approved design](2026-12-05-a2ui-collection-design.md) · SHA-256 `4cb539e712d370b0b15ddab7583008cceb8d6cee1496b65c3e44f4f8d7d5a46f`

## Quality gates

Run `cargo xtask ci`, static release staging and a fresh source review of each effect and its guard. Use the shipped site in Chrome for live DOM and layout assertions. Keep native timing and browser measurements separate. No AllSource fixture is needed for a local-only example.

## Stories in dependency order

### 1. Render bound surfaces without per-node model copies

Compare native release SSR bytes and median of ten warm renders. Exercise default and delegated writes with cargo test -p rv2-a2ui-dioxus.

### 2. Expose the complete catalog in one local print job

Use cargo test -p web to check reachability, refusal, bounded edits and stale actions. Verify all 26 reviewed assets before release.

### 3. Exercise the staged UI in Chrome

Visit all 13 names at 320, 390 and 1280 in both themes. Test keyboard, motion, reset, errors and wire output. Reject repeated paste above 128 UTF-8 bytes without losing focus. Compare images blocked and enabled.
