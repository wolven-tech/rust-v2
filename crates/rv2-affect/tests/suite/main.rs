//! Integration tests for `rv2_affect`, one child module per area, linked as one binary
//! so the crate pays for one test link instead of one per file.

#[path = "../common/mod.rs"]
mod common;

mod content;
mod inputs;
mod internal_helpers;
mod navigation;
mod overlays;
mod primitives;
mod pub_helpers;
mod step_rail;
mod visuals;
