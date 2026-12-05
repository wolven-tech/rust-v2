# Design for the A2UI collection

Add a public, statically rendered `/a2ui` collection to rust-v2 and link it from the kit page. A developer can choose any of the thirteen released components, try it in a small print-shop example, inspect its actual JSONL and reset. Render through `A2uiSurface`. Keep the artwork and demo data in the site. The renderer change removes a full model copy per node for every consumer, including the authenticated runway.

## Boundaries and evidence

The [brief](2026-12-05-a2ui-collection-brief.md) records the live mobile baseline, the source revisions and alternatives. This scope assumes the thirteen [agent-placeable instructions](../../crates/rv2-a2ui/src/catalog.rs). Rendergate's twelve composed examples already have artwork. The pending kit library in PR #59 serves a different registry. The collection needs no dependency on that PR. Keep [A2UI1–9](../architecture/004-a2ui-surface.md), both schema snapshots, authenticated actions, pricing and deployment outside the change.

## Browser journey

Use the existing shell, theme registers, spacing, typography and ISA controls. At wide widths use a compact grouped list next to a single open example. On phones put a labeled kit Select above the same example. Expose exactly one picker to focus and assistive technology per breakpoint. Default to Button. Selection replaces the keyed preview and clears its draft, response and validation state. Reset does the same while preserving selection. Keep focus on the control that initiated either change. After a viewport change move focus to the corresponding visible picker only if the hidden picker owned focus.

Show the exact component name, its job from the catalog and its object together. Place the real task below, then Reset and a disclosure for the wire messages. Render the same validated opening messages as escaped text, plus the latest action context and accepted response when available. Mark the examples as local samples once. The server renders the initial example and payload. Enable interactive controls after hydration with a short fallback notice for visitors without scripting. Selection and reset require no page reload or persistent storage.

| Group | Component | Exercise | Art |
|---|---|---|---|
| Input | Button | Calculate sheet count from current copy quantity | Push switch |
| Input | TextField | Name a print job and see the bound name | Writing slot and cursor |
| Input | UnitField | Enter copies with a unit and see the bound value | Caliper |
| Reading | Heading | Show the job title at a valid level below the page heading | Letterpress H |
| Reading | Text | Read wrapping job notes | Proof sheet |
| Reading | Callout | Read a paper-stock warning with a text label | Attention placard |
| Reading | Stamp | See a labeled proof status | Hand stamp |
| Layout | Card | Group paper and quantity in one tray | Tabbed index card |
| Layout | Column | Read ordered preparation steps | Stacked trays |
| Layout | Grid | See paper choices become one column on a phone | Divided parts tray |
| Output | Meter | Compare used paper with capacity | Dial |
| Output | StatStrip | Compare labeled quantities | Counter bank |
| Output | ResultPanel | Calculate and announce the required sheets | Receipt printer |

Each selected instruction must be present in the fixture. Composition with other catalog entries is allowed. Button and ResultPanel share a fixture with a bound UnitField, calculation action and result. Start with 10 copies, two sheets per copy. A valid submission of 12 yields 24 sheets. Accept only ASCII integer digits in the range 1–999. Keep invalid drafts editable, suppress a stale result, show a linked or announced correction and restore the result on the next valid submission. Reset restores 10 and clears the last action. Treat user text only as data.

## Rendering and motion

At [NodeView](../../crates/rv2-a2ui-dioxus/src/lib.rs), borrow the current model during synchronous value resolution. Retain the reactive signal read, use owned values in callbacks and release the guard before descendants or event handlers write. Button must read the current model on activation. Preserve missing-root and missing-child skeletons, keyed order, disabled actions and field labels. No memo keyed only by surface ID.

Give changed results brief opacity feedback, at most 160 ms, without remounting the input or moving focus. Reduced motion and forced colors must retain immediately readable status. No idle motion. Use the [original object study](a2ui-art/source.md) for static WebP crops at 144 and 288 pixels, each at most 24 KiB, with fixed square dimensions, responsive source selection and empty alternative text next to the name. Mount one illustration. Reserve the square if decoding fails. The shared renderer imports no artwork, web client or runtime graphics engine.

## Semantic ISA

The selection is a closed catalog name. Bundled fixture builders and reviewed asset bindings belong to the host. Browser input, generated pixels and parsed messages confer no authority to choose file paths, issue requests or invoke external actions.

| Core | Closed binding | Rule |
|---|---|---|
| Cognitive | study + crop specification → reviewed square per catalog name | Generated proposals carry no approval |
| Memory | catalog name → fixture messages and static asset pair | Exact name match, fixture-local surface and draft |
| Normative | candidate messages or action → valid value or typed refusal | Apply schema and check fixture identity before accepting |
| Execution | verified fixture → render, local response or static file | Explicit kit elements, owned signal, reviewed paths |
| Meta-cognitive | benchmark case → counts, bytes, durations | Observations cannot modify the catalog |

All new application effects are reversible. Inputs are a closed name, Reset, disclosure state, text on an existing declared binding or `ActionRequest`. The only sample callback accepts the active print fixture, its exact button ID, action name and sole copies context key. Numerical output is bounded by 1,998 sheets. Use existing protocol types. Reject foreign IDs and unexpected fields. There is no new remote action, tenant write, billing event or storage of draft text.

| Sink | VERIFY and success test | Refusal and recovery test |
|---|---|---|
| Build output and site asset GET | Fixed route and literal Dioxus assets, bijection with catalog names, source digest, crop bounds, dimensions and byte cap checked before staging. Inspect staged HTML and selected asset requests. | Reject missing, duplicate, oversize or invalid images. Unknown selection cannot construct a URL. Restore reviewed input and rebuild. |
| Fixture replacement and DOM | Build into a fresh `Surfaces`, apply all messages successfully, require complete root and selected node, then publish the signal. Emit escaped text using ordinary RSX. | Malformed batch leaves prior preview intact and reports fixture name and failure. Markup-like field text renders literally. Reset restores a valid fixture. |
| Model write and local action | Existing typed field binding and active surface. Validate exact source, event, context and copy count before computing a response. Compare serialized messages and UI after typing. | Reject stale or forged requests and invalid numbers without producing a result. Keep user input local, signal the error and allow correction. |

Catalog selection → checked fixture → renderer → bound edit → validated local calculation → checked update → result and wire disclosure. The ordinary site load may request its existing site assets. The sample makes no API calls. Capture failures by fixture and reason without logging user values.

Use a new monotonically increasing fixture generation on each successful reset or selection. Include it in the surface ID and preview key. Compare action context with the current bound string. Invalidate any previous calculation on edit, even before resubmission. Bound demo text at the host and never truncate the context to make it pass.

Pass an optional host edit handler through `A2uiSurface` to both field types. When set, it takes responsibility for the write before the model changes. Without it the authenticated consumer keeps its current write path. Verify the generation, field ID and binding. For an active edit, clear the result, action and response together, even on an oversized paste or a return to the previous value. Accept up to 128 UTF-8 bytes as an editable draft. Reject a longer edit in full, restore the last accepted draft visibly, announce the limit and block submission until the next accepted edit or Reset. Never transfer the rejected text to the model, disclosure or logs. Test oversized paste and correction, stale events, 12 → 13 → 12 without resubmission, and unchanged default writes in the authenticated flow.

The [affectUI Pro comparison](2026-12-05-a2ui-collection-brief.md#interaction-reference) informs the feedback rules. Keep the existing [ResultPanel live region](../../crates/rv2-ui/src/readout.rs#L158) mounted for updates, with a neutral pending value until submission. Announce errors separately. Avoid duplicate announcements.

## Acceptance

- Public entry through `/kit` and direct `/a2ui` load work in the staged site. Test static HTML before hydration, then visit all thirteen entries. Assert one mounted preview, real protocol data and correct crop. The full catalog and released-schema tests continue to pass.
- Verify keyboard and screen-reader names, visible focus, accurate heading levels, input errors, disclosure, reset and navigation in light and dark at 320, 390 and 1280 px. Aim for 44 px primary targets, WCAG AA contrast, zero page overflow and Calculate visible at 390 × 844 on first load. Test image failure, reduced motion and forced colors.
- Compare the same local release-build renders before and after the borrowing change with 128 bound leaves and an unused 256 KiB payload. Require identical output and zero complete-model copies per node. Record median render time over ten warm iterations and asset bytes. Compare page layout shifts and interaction latency with images enabled and blocked. Record lab results separately from field metrics.
- Run the repository gate, static release staging, real browser journey and fresh-context review. Keep source-bound screenshots with the review. Architecture and catalog mapping are rock. Responsive layout, image legibility and runtime speed are sand until measured.

## Review history

First draft `88ac5a2536fe913b405e1c53106077ae1a7e593715a1aad886f6e0916f5114d4`. [Review A](2026-12-05-a2ui-collection-design-review-a-r1.md) and [review B](2026-12-05-a2ui-collection-design-review-b-r1.md) identified edit handling as a test and design concern.

[Review A](2026-12-05-a2ui-collection-design-review-a.md) and [review B](2026-12-05-a2ui-collection-design-review-b.md) assess this digest independently. Approval is recorded on the Chronis epic.
