//! Integration tests for `rv2_isa`, one child module per area, linked as one binary
//! so the crate pays for one test link instead of one per file.

mod compose;
mod graph;
mod index;
mod isa;
mod library;
mod repo;
mod report;
mod screens;
mod surface;
