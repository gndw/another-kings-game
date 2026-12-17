use bevy_ecs::prelude::*;

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameClock {
    pub speed: u32,
    pub paused: bool,
}
