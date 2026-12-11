use bevy_ecs::prelude::*;

/// How fast game time runs. The shell reads it to decide how often to call `Simulation::tick`;
/// the simulation itself never looks at the wall clock.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameClock {
    /// Days per second; always one of `Calendar::speeds`.
    pub speed: u32,
    pub paused: bool,
}
