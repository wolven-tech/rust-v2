//! Integration tests for `rv2_ui`, one child module per area, linked as one binary
//! so the crate pays for one test link instead of one per file.

#[path = "../common/mod.rs"]
mod common;

mod ad_coordinator;
mod ad_gate;
mod affiliate;
mod bet_templates;
mod catalogue;
mod command_select;
mod consent_footer;
mod field_contracts;
mod instructions;
mod readout;
mod records;
mod tactile;
