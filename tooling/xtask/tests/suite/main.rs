//! Integration tests for xtask, linked as one binary. `process.rs` and
//! `process_signal.rs` stay separate: one sets environment variables and the
//! other sends a process-wide stop.

mod actions;
mod ci_state;
mod cloudflare;
mod collection_art;
mod common;
mod compose;
mod core_version;
mod discovery;
mod dockerfile;
mod gates;
mod kit_colours;
mod kit_eval;
mod kit_prefixes;
mod kit_reach;
mod no_doctests;
mod pre_push;
mod protection;
mod release_profile;
mod shadcn_gates;
mod ssg_template;
mod styles_digest;
mod vendor_auth;
mod walk;
