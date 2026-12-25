//! The `rv2-ui` instruction set, readable and enforceable outside this
//! repository.
//!
//! Most products built on the kit are forks that carry their own copy of
//! `crates/rv2-ui`, and some depend on it by git revision. Neither sees this
//! repository's docs or runs its `cargo xtask ci`, so the agents working in
//! them guessed at the vocabulary and nothing caught a raw `button`. This crate
//! is the part that travels:
//!
//! - [`isa`] — UI7, the scan that fails an app writing a raw control, heading
//!   or link, and names the instruction to use instead.
//! - [`index`] — every instruction with its intent, props, an example and the
//!   tests that pin it, generated from source into
//!   `docs/design-system/kit-index.{md,json}`.
//! - [`library`] — the same for `rv2-kit`, `rv2-shadcn` and `rv2-affect`,
//!   ranked by tier, into `docs/design-system/library-index.json` and
//!   `library/<crate>.md`. [`surface`] walks each crate's public modules and
//!   [`gallery`] reads the gallery registry for groups, slugs and specs.
//! - [`graph`] — the same components as a graph, with what each one
//!   composes, into `docs/design-system/kit-graph.json`.
//! - [`a2ui`] — which instructions an agent may place through the A2UI
//!   catalog, read from `rv2_a2ui::catalog::COMPONENTS`.
//!
//! - [`compose`] — the composition gate: every routed page mounts a prebuilt
//!   screen or block. [`product`] reads the product sources, [`routes`] each
//!   app's `Routable` enum, [`ratchet`] the shrinking list of pages that fail
//!   today and [`repo`] which repository is being judged. [`screens`] holds
//!   `docs/design/SCREENS.md` to the same pages, and [`report`] audits
//!   another repository at one commit.
//!
//! `cargo xtask ci` runs them against this repository.

pub mod a2ui;
pub mod compose;
pub mod equivalents;
pub mod gallery;
pub mod graph;
pub mod index;
pub mod isa;
pub mod library;
pub mod product;
pub mod ratchet;
pub mod repo;
pub mod report;
pub mod routes;
pub mod screens;
pub mod surface;
pub mod tree;

/// The index as of the commit this binary was built from, for repositories
/// with no copy of the kit's source, and for forks, whose gate must not read
/// the fork's own copy.
pub const EMBEDDED: &str = include_str!("../../../docs/design-system/kit-index.json");
/// The other UI crates, as of the same commit.
pub const EMBEDDED_LIBRARY: &str = include_str!("../../../docs/design-system/library-index.json");
/// The component graph, as of the same commit.
pub const EMBEDDED_GRAPH: &str = include_str!("../../../docs/design-system/kit-graph.json");

/// The Library built into this binary.
pub fn embedded() -> index::Fallible<library::Library> {
    library::Library::from_json(EMBEDDED, EMBEDDED_LIBRARY, EMBEDDED_GRAPH)
}
