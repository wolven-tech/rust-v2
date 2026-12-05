# Wiring

Trace forwards to the consumer and back to the producer. Match wire IDs and binding paths literally.

- `git grep -nE 'Runway|runway|A2uiSurface|on_action' -- apps crates/rv2-client` locates the dashboard route, producer, event handling and response. Compare `git grep -nE 'COMPONENTS|ServerBody|apply_all|NodeView|set_value' -- crates/rv2-a2ui crates/rv2-a2ui-dioxus` with `docs/architecture/004-a2ui-surface.md`. Exercise a real action after changing a bound field, then a replacement, invalid update and replay. Check old state after rejection at the promised transaction boundary.
- `git grep -nE 'login|tenant_id|jobs|OTLP' -- AGENTS.md` records a form POST that could not submit JSON, Core returning an empty success without tenant scope, jobs running per instance and a background exporter that can fail while the API serves. Match each touched path to the receiving handler, folded store or collector.
- For fixes, name the invariant and locate the assertion. Inspect siblings for the same defect.

## State transitions

For every loop, batch, queue, retry, park, lease, slot or state transition the diff touches:

1. **What happens to the second element?** Not the first. The second, and the last. Is anything
   about element *n* derived from a bound element 1 happened to satisfy — a length cap, an index,
   a preallocated buffer, an id built from a growing prefix?
2. **What happens when one element fails?** Does the failure abort the batch or skip the element?
   Is the error attributed to the element that produced it, or to whatever the loop variable
   happens to hold? Does a partial failure leave the batch half-committed?
3. **What happens on the exit paths — every one of them?** Enumerate the states that release a
   resource and the states that hold it, and confirm the diff's new state is in exactly one list.
   A new terminal state, a new park, a new review gate and a new abort are each a door.
4. **What happens when it runs twice, or concurrently?** Is the id deterministic, and is that
   intended idempotency or an accidental swallow? Does a second concurrent run see the first's
   partial state? Is "already exists" handled as success or retried?
