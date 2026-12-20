# A2UI collection

[PR #62](https://github.com/wolven-tech/rust-v2/pull/62) · [Design](../plans/2026-12-05-a2ui-collection-design.md) · [Code review](../plans/2026-12-05-a2ui-collection-code-review.md) · [Rendering measurements and reproduction steps](../review/2026-12-05-a2ui-collection.html)

The kit links to `/a2ui`. Each of the 13 catalog names opens a validated example. One surface and illustration are active. The wire disclosure shows the opening messages, the latest calculation request and its accepted response. No customer data or remote action is required.

![Light mobile calculation](../review/assets/a2ui-collection/390-light.png)

[Dark desktop calculation](../review/assets/a2ui-collection/1280-dark.png)

## Drift and limits

The route and data flow match the approved design. Dioxus 0.7.10 converts the small WebPs into larger lossless images. Staging therefore checks each reachable file against its name and known encoding, restores the reviewed bytes and verifies the digest. This keeps the largest illustration at 6,136 bytes. A new encoder must be reviewed before updating the pinned digests.

The only new browser requests are static site assets. Field interception is optional. The renderer tests exercise both fields without it. The collection keeps numeric errors editable and rejects oversized drafts before model storage. Reset changes the generation to invalidate prior callbacks.

The [Chrome workflow](https://github.com/wolven-tech/rust-v2/blob/c3d76acd7071b96d4aef5bfb4afc6cab1266f0b1/.github/workflows/collection.yml) tests staged files (deleted in #66; `cargo xtask collection` runs the same journey by hand). Timing covers a local DOM update. The original art is a raster study. Deployment on Rendergate, editable 3D geometry and commercial packaging are outside this PR.
