//! Integration tests for xtask, linked as one binary. `process.rs` and
//! `process_signal.rs` stay separate: one sets environment variables and the
//! other sends a process-wide stop.

mod actions;
mod cloudflare;
mod collection_art;
mod discovery;
mod dockerfile;
mod gates;
mod kit_colours;
mod kit_eval;
mod kit_prefixes;
mod kit_reach;
mod no_doctests;
mod protection;
mod release_profile;
mod ssg_template;
mod vendor_auth;
mod walk;
