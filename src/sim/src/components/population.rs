//! A population class from `populations.ron` (peasant…): the kind of people who work buildings.

use bevy_ecs::prelude::*;

use super::ResourceAmount;

/// Stable id from `populations.ron` (e.g. `"peasant"`); what `buildings.ron` refers to.
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct PopulationId(pub String);

#[derive(Component, Debug, Clone)]
pub struct PopulationName(pub String);

/// What one person of this class consumes each day.
#[derive(Component, Debug, Clone, Default)]
pub struct PopulationNeeds(pub Vec<ResourceAmount>);

/// The share of this class (from 0 to 1) who can work, when fed: the rest are children, the old
/// and those who keep house.
#[derive(Component, Debug, Clone, Copy)]
pub struct PopulationWorkforce(pub f32);

/// Some people of one population class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PopulationGroup {
    /// The population class entity.
    pub population: Entity,
    pub count: u32,
}
