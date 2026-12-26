//! Integration tests for the API, linked as one binary. `vertical_slice.rs`
//! stays separate because it sets environment variables; `tenant_reads.rs`
//! keeps its own path because `rv2-allsource` cites it.

mod a2ui_runway;
mod google_sign_in;
