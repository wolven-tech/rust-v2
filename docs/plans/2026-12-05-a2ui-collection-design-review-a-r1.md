---
design: docs/plans/2026-12-05-a2ui-collection-design.md
design-sha256: superseded
reviewed-sha256: 88ac5a2536fe913b405e1c53106077ae1a7e593715a1aad886f6e0916f5114d4
verdict: clean
---

# A2UI collection feasibility review

No blocking or should-fix findings. All thirteen names match the [catalog](../../crates/rv2-a2ui/src/catalog.rs#L139). The study's SHA-256 matches [its recorded digest](a2ui-art/source.md).

The [surface API](../../crates/rv2-a2ui/src/surface.rs#L93) and [child lists](../../crates/rv2-a2ui/src/catalog.rs#L407) let the host walk from the root and check that the selected instruction is reachable before publishing a replacement. The [renderer](../../crates/rv2-a2ui-dioxus/src/lib.rs#L58) copies the model during rendering and [reads it again at activation](../../crates/rv2-a2ui-dioxus/src/lib.rs#L195). Borrowing it during rendering preserves that second read.

In implementation, test a paste beyond the host's text limit and an edit from 12 to 13 and back to 12 without resubmission. The [field write](../../crates/rv2-a2ui-dioxus/src/lib.rs#L227) currently accepts the whole string. An optional host edit handler can enforce the limit before storage and clear the previous result on each edit without changing the wire schema.

This review inspected source only. Browser behavior, crop quality and performance remain unmeasured.
