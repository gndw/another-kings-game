use bevy_ecs::prelude::*;

use super::Point;

#[derive(Component, Debug, Clone, Copy)]
pub struct HillPosition(pub Point);

#[derive(Component, Debug, Clone, Copy)]
pub struct HillSize {
    pub width: f32,
    pub height: f32,
}
