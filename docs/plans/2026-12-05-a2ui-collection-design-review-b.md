---
design: docs/plans/2026-12-05-a2ui-collection-design.md
design-sha256: 4cb539e712d370b0b15ddab7583008cceb8d6cee1496b65c3e44f4f8d7d5a46f
verdict: clean
---

# Independent design review B

[Finding 1](2026-12-05-a2ui-collection-design-review-b-r1.md#L9) is closed. The [edit contract](2026-12-05-a2ui-collection-design.md#L61-L65) puts the host in control before either field writes, clears prior results on every active edit and specifies recovery above 128 UTF-8 bytes. It preserves the default write for the [authenticated runway](../../apps/app/src/runway.rs#L81). No blocking findings.

## Carried to Plan

Check the actual input value and focus in the browser after two consecutive rejected pastes. Both [text](../../crates/rv2-ui/src/form.rs#L84) and [unit](../../crates/rv2-ui/src/form.rs#L236) inputs render the bound string. On rejection that string stays unchanged, so a model assertion alone cannot prove the browser restored the draft. For the text field, try 64 copies of `é` (128 bytes) and then append one ASCII character.
