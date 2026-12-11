//! `BuildingProduced`: a building has put this month's output into its internal storage.

use bevy_ecs::prelude::*;

use crate::components::ResourceAmount;

/// Triggered by `producing_resources` for every active building that produces, once its output
/// is in its internal storage. The settlement's administration observes it
/// (`administering_production`) and decides what to do with the goods.
#[derive(EntityEvent, Debug, Clone)]
pub struct BuildingProduced {
    /// The building that produced.
    pub entity: Entity,
    /// What went into its internal storage: its output, less what didn't fit.
    pub goods: Vec<ResourceAmount>,
}
