#[path = "__basic__/mod.rs"]
mod basic;
pub use basic::constants::{
    DEFAULT_HEIGHT, DEFAULT_LEAD_IN_FRAMES, DEFAULT_MAX_CAPTURE_FRAMES,
    DEFAULT_MIN_DISTINCT_COLORS, DEFAULT_WARMUP_FRAMES, DEFAULT_WIDTH,
};
pub use basic::structs::RenderedState;

pub mod config;
pub use config::Config;
