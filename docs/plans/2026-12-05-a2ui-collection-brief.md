# A2UI collection

A developer evaluating the renderer should be able to choose any released instruction, see a real example, edit a binding, exercise an action and inspect the messages that produced it. The public examples on Rendergate demonstrate twelve composed kit items. The agent protocol has its own catalog of thirteen instructions.

## Baseline on 5 December 2026

- The [catalog](../../crates/rv2-a2ui/catalog/rv2-v1.json) and [renderer](../../crates/rv2-a2ui-dioxus/src/lib.rs) on rust-v2 `cb227a6` match the respective crate trees on Rendergate `e0ef61a`. Graph traversal links `A2uiSurface` to `NodeView` and `Surfaces`. Each node currently clones the whole bound data model. Local Allstack recall reported no project store.
- In Chrome at 390 × 844, the first Deny control started at 742 px on the [live catalog](https://www.rendergate.dev/catalog), down from [1,036 px on 3 December](../review/2026-12-03-affectui-comparison.md). All twelve articles now have images. The [demo URL](https://www.rendergate.dev/demo) showed Page not found. Deployment SHA is unknown.
- [PR #59](https://github.com/wolven-tech/rust-v2/pull/59) adds the separate kit and affectUI galleries. Its sidebar already provides preview controls. Its registry describes Rust modules, while an agent may place only entries in the wire catalog.

## Interaction reference

In authenticated Chrome on 5 December, the Code view for [Approval Card](https://www.affectui.com/components/approval-card) showed a polite status announcement. [Agent Guardrails](https://www.affectui.com/screens/agent-guardrails) marked the rule test result as a status. Both defined reduced-motion styles. The Rust [ResultPanel](../../crates/rv2-ui/src/readout.rs#L158) already announces its value politely. Keep that region stable and animate only a changed result. This source check covered those two implementations and did not test speech output. The [earlier inventory](../review/2026-12-03-affectui-comparison.md) records wider source availability.

## Choice

Use a single active preview in the public rust-v2 site. This gives the phone a short path to the chosen instruction and bounds the live component tree. A long gallery would mount every fixture. Adding samples to the authenticated runway would require a session and a running API. The ritual decision tool preferred one mounted preview (0.88) over mounting all (0.06).

The proposed collection covers the thirteen entries accepted by `rv2:a2ui/catalog/v1`. The reference implementation belongs in rust-v2. Rendergate deployment and commercial packaging require separate decisions. The [design](2026-12-05-a2ui-collection-design.md) sets the interaction, performance and artwork checks.
