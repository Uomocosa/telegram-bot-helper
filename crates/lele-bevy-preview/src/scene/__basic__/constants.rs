use bevy::picking::backend::HitData;
use bevy::prelude::Entity;

pub const MAX_STATES: usize = 32;
pub use lele_preview_core::timeline::{MAX_FPS, MAX_TIMELINE_FRAMES};
pub const SYNTHETIC_HIT: HitData = HitData {
    camera: Entity::PLACEHOLDER,
    depth: 0.0,
    position: None,
    normal: None,
    extra: None,
};
