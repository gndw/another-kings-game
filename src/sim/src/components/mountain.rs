use bevy_ecs::prelude::*;

use super::Point;

/// The middle of the mountain's foot (its base line), in map units. The peak rises above it.
#[derive(Component, Debug, Clone, Copy)]
pub struct MountainPosition(pub Point);

/// Base width and height (foot to peak), in map units.
#[derive(Component, Debug, Clone, Copy)]
pub struct MountainSize {
    pub width: f32,
    pub height: f32,
}
