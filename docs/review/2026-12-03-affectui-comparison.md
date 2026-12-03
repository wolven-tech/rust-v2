# rust-v2 and affectUI · 3 December 2026

The rust-v2 index and asset names match 237 of the 282 affectUI paths observed in Chrome, including the twelve Rendergate examples. These counts measure catalog mappings. Visual and behavioral parity remain unverified. [Rendergate catalog](https://www.rendergate.dev/catalog) · [affectUI library](https://www.affectui.com/components)

## What was checked

- **Public previews.** The mobile comparison collected text, controls and positions from twelve demo pairs. Keyboard denial was the only interaction measured on both sites. There was no paired screen test.
- **Authenticated Pro access.** In Chrome, the Code tab displayed a named TSX file with an export for each of the twelve Clean components below and two of the 55 screens. This check established source availability. It did not compare implementations or test the other 53 screens. [Agent / Run Detail](https://www.affectui.com/screens/agent-run-detail) · [Agent / Guardrails](https://www.affectui.com/screens/agent-guardrails)
- **Screen interaction.** In the Guardrails sample, selecting Spend cap opened a rule with a $2 limit. Choosing Try an example reported that $2.04 would be blocked. Run Detail has an indexed Rust spec. Guardrails has no mapped Rust screen in either inventory. [Agent Run Timeline spec](../specs/rv2-kit/screens/agent-run-timeline.md)

## Inventory

The fetched `main` is `8d425af19bb99fd9bd9d32f8c7ae0e72083cb753`. The initial public navigation listed 281 distinct detail paths. The authenticated Chrome check listed 282, including Agent Branches. The table uses the latter snapshot. Match the 74 MIT ports by asset slug and the 163 clean-room items by their indexed public paths and corresponding Rust modules. Exclude the original `StepRail` and the theme bridge. The 13 components of the agent-placement protocol are a separate, closed vocabulary. A functional counterpart does not automatically qualify for agent placement. [Port policy](../architecture/005-rv2-affect.md) · [Functional index](../specs/rv2-kit/README.md) · [A2UI catalog](../../crates/rv2-a2ui/catalog/rv2-v1.json)

| Public family | affectUI | MIT ports | Clean-room items on main | Total on main | Additional in worktree | Unmatched across both |
|---|---:|---:|---:|---:|---:|---:|
| Components | 169 | 51 | 88 | 139 | 27 | 3 |
| Screens | 55 | 0 | 46 | 46 | 8 | 1 |
| Blocks | 16 | 2 | 13 | 15 | 1 | 0 |
| Illustrations | 31 | 17 | 12 | 29 | 1 | 1 |
| Motion | 11 | 4 | 4 | 8 | 3 | 0 |
| **Total** | **282** | **74** | **163** | **237** | **40** | **5** |

At inspection, `feat/kit-library-sidebar` had 40 additional public paths, each with a spec, Rust source and a gallery reference, in uncommitted work based on the same SHA. Including them yields 277 indexed paths. Their build and behavior remain unverified. The historical screenshot ratings cover an earlier inventory. [Prior parity review](../plans/2026-11-23-rv2-kit-pro-parity-and-theming.md)

### Five unmatched paths

- A timeline of parallel agent runs and their joins. [Agent Branches](https://www.affectui.com/components/agent-branches) · Pro
- A sequence of model decisions with intermediate values and cost. [Decision Pipeline](https://www.affectui.com/components/decision-pipeline) · Pro
- Changes in search ranking and the cutoff for inclusion in a prompt. [Rerank List](https://www.affectui.com/components/rerank-list) · Pro
- A dashboard of policy events requiring review. [Agent / Guardrails](https://www.affectui.com/screens/agent-guardrails) · Pro
- A visual map of model providers connected to one hub. [Model Orbit](https://www.affectui.com/illustrations/model-orbit) · Public install

Apply the clean-room policy to any new Pro counterpart. Inspect the license and any third-party marks before reusing assets. Public availability alone does not establish redistribution rights.

## Mobile discovery

Chrome 158.0.8127.89, 390 × 844 CSS pixels, light appearance, reduced motion, initial state. The last two columns show the vertical position in pixels of each Rendergate article on one continuous page and the preview on its dedicated affectUI page. These are navigation measurements. The sites use different wrappers and sample data.

| Rendergate | affectUI | Catalog top | Dedicated preview top |
|---|---|---:|---:|
| [`ConsentRequestCard`](../specs/rv2-kit/components/consent-request-card.md) | [Approval Card](https://www.affectui.com/components/approval-card) | 618 | 473 |
| [`AssistantMemoryManager`](../specs/rv2-kit/components/assistant-memory-manager.md) | [Memory Panel](https://www.affectui.com/components/memory-panel) | 1279 | 541 |
| [`AgentQuestionCard`](../specs/rv2-kit/components/agent-question-card.md) | [Decision Card](https://www.affectui.com/components/decision-card) | 2141 | 461 |
| [`PendingDecisionStack`](../specs/rv2-kit/components/pending-decision-stack.md) | [Approval Gates](https://www.affectui.com/components/approval-gates) | 2792 | 473 |
| [`DecisionReviewQueue`](../specs/rv2-kit/components/decision-review-queue.md) | [Review Center](https://www.affectui.com/components/review-center) | 3620 | 473 |
| [`SourceLinkedAnswer`](../specs/rv2-kit/components/source-linked-answer.md) | [Cited Answer](https://www.affectui.com/components/cited-answer) | 4771 | 541 |
| [`GroundedReply`](../specs/rv2-kit/components/grounded-reply.md) | [AI Answer](https://www.affectui.com/components/ai-answer) | 5335 | 449 |
| [`InlineEditReview`](../specs/rv2-kit/components/inline-edit-review.md) | [Inline Diff](https://www.affectui.com/components/inline-diff) | 5963 | 449 |
| [`QuickActionPalette`](../specs/rv2-kit/components/quick-action-palette.md) | [Command Menu](https://www.affectui.com/components/command-menu) | 6469 | 449 |
| [`ExpandableWorkItemCard`](../specs/rv2-kit/components/expandable-work-item-card.md) | [Project Card](https://www.affectui.com/components/project-card) | 7379 | 541 |
| [`InterAgentMessageFeed`](../specs/rv2-kit/components/inter-agent-message-feed.md) | [Collaboration Stream](https://www.affectui.com/components/collaboration-stream) | 8038 | 485 |
| [`PromptInputBar`](../specs/rv2-kit/components/prompt-input-bar.md) | [Chat Composer](https://www.affectui.com/components/chat-composer) | 8887 | 425 |

The first Deny button starts at 1,036 px on Rendergate and 834 px on affectUI. Neither button fits entirely above the 844 px fold. The twelfth Rendergate article starts at 8,887 px. All twelve repeat “Example”. A family index with direct component links, one page-level example notice and shorter introductions would reduce scrolling. Keep version and approval status close to each working preview.

## Decision, focus and rendering cost

In each public demo, hover over Deny, focus it, then press Enter. Both demos focus their resolved row. In normal motion affectUI animates between states and offers Replay. Rendergate settles the resolved row and shrinks the article by 298 px. Its evidence row still reads “Declined · No render” after the working demo shows Declined. Label this as missing saved evidence and offer a reset in the example wrapper. With reduced motion neither demo emitted a keyframe animation on denial. affectUI still emitted a height transition event.

| Chrome measurement | Rendergate | affectUI |
|---|---:|---:|
| Wrapper height before → after, CSS px | 629 → 332 | 436 → 436 |
| Layouts after Enter, three runs | 1 / 1 / 1 | 68 / 68 / 68 |
| Layout time, median | 0.24 ms | 12.28 ms |
| Idle layouts, three runs | 0 / 0 / 0 | 2 / 0 / 1 |

Each run used a fresh page, 390 × 844, light, normal motion. Take Chrome DevTools Protocol `Performance.getMetrics` deltas for `LayoutCount` and `LayoutDuration` over 700 ms idle and 700 ms following Enter. These are whole-page measurements for a single interaction. They cannot establish framework speed, field Core Web Vitals or a catalog-wide performance ranking. The local Rendergate `origin/main` and rust-v2 `main` share the exact `crates/rv2-kit` tree `cb41c732043604ae1dcf6a8e67b6bfa55bf5f629`. The deployed build SHA was unverified.

## Design decisions proposed for review

1. Reserve the preview height while switching states. Keep focus on the result and animate only the result's transform or opacity. Replay should restore the starting fixture and keyboard focus. Recheck the next article's position and layout count.
2. Give each component its own original 3D study in the browsing index. For consent, a signature plate slides into a stamped receipt. For inline edits, two registered sheets reveal one replacement. Reuse lighting and camera across the collection. Keep the working controls clear of illustration.
3. Deliver static images with reserved dimensions and lazy loading below the fold. Keep editable scenes and provenance. Verify the initial viewport and keyboard journey at 320, 390 and 1280 px in both themes, with reduced motion and without artwork. [Art standards](../NEXT_BET_START.md)

Dark-mode parity, full state matrices, screen readers and other components’ animation costs remain unverified. The review contains no licensed source or artwork.
