//! Integration tests for `rv2_shadcn`, one child module per area, linked as one binary
//! so the crate pays for one test link instead of one per file.

mod blocks_auth;
mod blocks_links;
mod blocks_oauth;
mod blocks_sidebar;
mod class;
mod components_a;
mod components_b;
mod components_c;
mod components_d;
mod dashboard_model;
mod models;
