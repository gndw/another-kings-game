//! A population class from `populations.ron` (peasant…): the kind of households that work buildings.

use bevy_ecs::prelude::*;

use super::ResourceAmount;

/// Stable id from `populations.ron` (e.g. `"peasant"`); what `buildings.ron` refers to.
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct PopulationId(pub String);

#[derive(Component, Debug, Clone)]
pub struct PopulationName(pub String);

/// What a household of this class needs each day, by its size: every size it can have, smallest first.
#[derive(Component, Debug, Clone, Default)]
pub struct PopulationNeeds(pub Vec<SizeNeeds>);

impl PopulationNeeds {
    /// What a household of `size` people needs each day; nothing for a size that isn't listed.
    pub fn of(&self, size: u32) -> &[ResourceAmount] {
        self.0.iter().find(|s| s.size == size).map_or(&[], |s| &s.needs)
    }
}

/// What a household of `size` people needs each day.
#[derive(Debug, Clone)]
pub struct SizeNeeds {
    pub size: u32,
    pub needs: Vec<ResourceAmount>,
}
