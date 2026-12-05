---
design: docs/plans/2026-12-05-a2ui-collection-design.md
design-sha256: 4cb539e712d370b0b15ddab7583008cceb8d6cee1496b65c3e44f4f8d7d5a46f
verdict: clean
---

# A2UI collection feasibility review, round 2

No blocking findings. The [edit contract](2026-12-05-a2ui-collection-design.md#L61) covers both round 1 cases. An oversized paste invalidates the result and blocks submission until correction or reset. Returning to 12 after typing 13 cannot revive the earlier calculation. Both [field callbacks](../../crates/rv2-a2ui-dioxus/src/lib.rs#L169) can delegate before the shared write. The default write path remains available to the authenticated host.

## Carried to Plan

In the browser, test a 128-byte draft containing multibyte characters, then paste one more byte. Check the focused input's live value as well as the model. The [kit fields](../../crates/rv2-ui/src/form.rs#L84) report edits after the browser has changed the input, so leaving the model unchanged may leave rejected text visible. Repeat the refusal before correcting it.

Source review only. Browser behavior and render performance remain unmeasured.
