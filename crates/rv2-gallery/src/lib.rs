//! The rv2 component gallery: a live demo for every rv2-kit module and every
//! rv2-affect item, and the registry the public site browses.
//!
//! **Layer 2, WASM-safe.** The site (`apps/web`) renders these demos in
//! the browser, so nothing here may reach a server-only crate.

#![allow(non_snake_case)] // Dioxus components are PascalCase by convention.

pub mod affect;
pub mod kit;
pub mod registry;
pub mod shadcn;

/// The rv2 register bridge the demos need to pick up their colours. Re-exported so
/// a host that only depends on this crate can mount it.
pub use rv2_affect::Rv2Theme;

use dioxus::prelude::{Asset, asset, manganis};

/// The demos' stylesheet: the base every demo page needs, the kit demos'
/// rules, then the affect demos' rules. Served as one cached asset rather than
/// inlined into each of the ~280 component pages.
pub const STYLESHEET: Asset = asset!("/assets/gallery.css");

/// Waits `ms` in the browser and returns true. With no browser (SSR, tests) it
/// returns false at once, so a demo's ticking loop stops instead of spinning.
pub(crate) async fn tick(ms: u32) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        rv2_affect::dom::sleep(ms).await;
        true
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = ms;
        false
    }
}
