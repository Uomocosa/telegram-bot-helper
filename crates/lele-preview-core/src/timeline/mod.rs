#[path = "__basic__/mod.rs"]
mod basic;
pub use basic::constants::{MAX_FPS, MAX_TIMELINE_FRAMES};
pub use basic::structs::RenderedFrame;

mod clip_spec;
pub use clip_spec::ClipSpec;
