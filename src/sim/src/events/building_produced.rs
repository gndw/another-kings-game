//! `BuildingProduced`: a building has goods for the administration to collect.

use bevy_ecs::prelude::*;

use crate::components::ResourceAmount;

/// Triggered by `producing_resources` when a building has put a batch or harvest into its internal
/// storage, and again every day after while some of it is still there. The settlement's administration observes it
/// (`administering_production`) and decides what to do with the goods.
#[derive(EntityEvent, Debug, Clone)]
pub struct BuildingProduced {
    /// The building that produced.
    pub entity: Entity,
    /// What its internal storage holds of what it produces.
    pub goods: Vec<ResourceAmount>,
}
