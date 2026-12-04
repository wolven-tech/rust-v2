//! The rv2 component gallery: a live demo for every rv2-kit module and every
//! rv2-affect item, and the registry the public site browses.
//!
//! **Layer 2, WASM-safe.** The site (`apps/web`) and the two standalone
//! galleries in `apps/app/examples` both render these demos, so nothing here may
//! reach a server-only crate.

#![allow(non_snake_case)] // Dioxus components are PascalCase by convention.

pub mod affect;
pub mod kit;
pub mod registry;

/// The rv2 register bridge the demos need to pick up their colours. Re-exported so
/// a host that only depends on this crate can mount it.
pub use rv2_affect::Rv2Theme;
