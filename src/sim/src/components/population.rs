//! A population class from `populations.ron` (peasant…): the kind of people who work buildings.

use bevy_ecs::prelude::*;

use super::ResourceAmount;

/// Stable id from `populations.ron` (e.g. `"peasant"`); what `buildings.ron` refers to.
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct PopulationId(pub String);

#[derive(Component, Debug, Clone)]
pub struct PopulationName(pub String);

/// What one person of this class consumes each month.
#[derive(Component, Debug, Clone, Default)]
pub struct PopulationNeeds(pub Vec<ResourceAmount>);
