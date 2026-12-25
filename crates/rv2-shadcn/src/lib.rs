//! Dioxus port of shadcn/ui's MIT `new-york-v4` registry, pinned at
//! `shadcn-ui/ui` `b37b8de86abf8da35698ac8a0249118959330ed6`
//! (`docs/architecture/006-rv2-shadcn-and-library-index.md`).
//!
//! **Layer 2, WASM-safe, opt-in**, outside the instruction set: nothing in
//! `rv2-ui`, `rv2-affect` or `rv2-kit` depends on it. Each registry item is one
//! module, `components::<slug>` or `blocks::<slug>`, with shadcn's export names
//! (`Button`, `DialogContent`, `SidebarProvider`). Three helper modules are
//! private and are not registry items: `components::orientation`,
//! `blocks::docs` and `blocks::links`.
//!
//! ## Styling
//!
//! The classes are shadcn's with an `sh:` prefix, compiled once into the
//! crate's own `assets/shadcn.css`. Render [`ShadcnTheme`] once near the root;
//! `ShadcnTheme { base: true }` also links Tailwind's preflight for an app
//! with no Tailwind build of its own. App code passes unprefixed layout classes
//! through each component's `class` prop and never writes `sh:`.
//!
//! ## Behaviour
//!
//! Radix, cmdk, vaul and the other behaviour libraries are rebuilt in Rust.
//! Browser calls go through [`dom`] (web-sys, never `eval`); off-wasm they do
//! nothing, so every component renders under `dioxus-ssr`.
//!
//! Licences: `LICENSE-shadcn`, `LICENSE-lucide`, `LICENSE-tabler`,
//! `LICENSE-tw-animate-css`.

#![allow(non_snake_case)] // Dioxus components are PascalCase by convention.

pub mod blocks;
pub mod class;
pub mod components;
pub mod dom;
pub mod icons;
pub mod primitives;
mod theme;

pub use theme::ShadcnTheme;
