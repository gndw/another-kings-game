use bevy_ecs::prelude::*;

use super::Point;

#[derive(Component, Debug, Clone, Copy)]
pub struct MountainPosition(pub Point);

#[derive(Component, Debug, Clone, Copy)]
pub struct MountainSize {
    pub width: f32,
    pub height: f32,
}
