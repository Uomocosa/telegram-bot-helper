extern crate self as lele_preview_core;

#[path = "__basic__/mod.rs"]
mod basic;

pub use basic::constants::{LOCKS_DIR, LOG_DIR, NO_CREDENTIALS, STAGING_DIR, UNSENT_DIR};

pub mod error;
pub use error::Error;
// no test_usage necessary
