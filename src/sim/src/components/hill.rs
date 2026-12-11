use bevy_ecs::prelude::*;

use super::Point;

/// The middle of the hill's foot, in map units. Its top rises above it.
#[derive(Component, Debug, Clone, Copy)]
pub struct HillPosition(pub Point);

/// Base width and height (foot to top), in map units.
#[derive(Component, Debug, Clone, Copy)]
pub struct HillSize {
    pub width: f32,
    pub height: f32,
}
