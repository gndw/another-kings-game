//! A construction site: one more building of a kind its settlement already has, ordered by the player
//! (`Simulation::build`). What it takes is its kind's `BuildingKindConstruction`. First its materials
//! come from the storehouses (`supplying_sites`), then builders, households without a job, work on it
//! (`raising_buildings`); once done, the `BuildingCount` goes up by one and the site is gone.

use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use super::BuildingConstructions;

/// How many of a building the player can order at a time.
pub const MOST_AT_ONCE: u32 = 10;

/// The building there will be one more of. Bevy mirrors it to [`BuildingConstructions`]. Its builders have it
/// as their `HouseholdJob`, so it also has `BuildingHouseholds`.
#[derive(Component, Debug)]
#[relationship(relationship_target = BuildingConstructions)]
pub struct ConstructionOf(pub Entity);

/// The materials it still waits for, amount by resource entity; never 0. Building starts once there are none.
#[derive(Component, Debug, Clone, Default)]
pub struct ConstructionLacks(pub BTreeMap<Entity, u32>);

/// The work done on it, in full days: with all its builders at efficiency 1, a day adds 1.
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct ConstructionWork {
    pub done: f32,
    /// How much of it was done today.
    pub today: f32,
}

impl ConstructionWork {
    /// How many full days of work are left, out of `days`. Adding up fractions of days may fall a hair short
    /// of a whole one, which counts as done.
    pub fn left(&self, days: u32) -> f32 {
        let left = days as f32 - self.done;
        if left < 0.001 { 0.0 } else { left }
    }
}
