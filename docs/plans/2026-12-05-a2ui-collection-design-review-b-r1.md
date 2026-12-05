---
design: docs/plans/2026-12-05-a2ui-collection-design.md
design-sha256: superseded
reviewed-sha256: 88ac5a2536fe913b405e1c53106077ae1a7e593715a1aad886f6e0916f5114d4
verdict: findings
---

# Independent design review B

1. **Should — define how the host handles an edit before it reaches the model.** [The design](2026-12-05-a2ui-collection-design.md#semantic-isa) requires bounded text and invalidation on every edit. [A2uiSurface](../../crates/rv2-a2ui-dioxus/src/lib.rs#L24) exposes only an action callback. Both fields [write directly](../../crates/rv2-a2ui-dioxus/src/lib.rs#L169) and the button [copies the bound value](../../crates/rv2-a2ui/src/value.rs#L108) before the host can reject it. Checking only on submission leaves arbitrary pasted text in the model. Comparing the draft with the last submitted value can also revive an old result when the user edits back. Specify an optional host edit handler with the existing write as its default, or an equivalent mechanism. Choose the text limit and define visible recovery when a paste exceeds it. Test oversized paste and an edit back to the original quantity before resubmission. Verify that the authenticated consumer retains its current field behavior.
