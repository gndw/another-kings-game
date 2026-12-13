//! A population class from `populations.ron` (peasant…): the kind of households that work buildings.

use bevy_ecs::prelude::*;

/// Stable id from `populations.ron` (e.g. `"peasant"`); what `buildings.ron` refers to.
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct PopulationId(pub String);

#[derive(Component, Debug, Clone)]
pub struct PopulationName(pub String);

/// How households of this class can live (lifestyle entities), the most efficient first: the order a
/// household would choose them in. Never empty.
#[derive(Component, Debug, Clone)]
pub struct PopulationLifestyles(pub Vec<Entity>);

impl PopulationLifestyles {
    /// The least efficient: how one lives that can't afford any other.
    pub fn worst(&self) -> Option<Entity> {
        self.0.last().copied()
    }
}

/// The lifestyle the steward pays a household of this class without a job enough for (`paying_wages`). Only
/// on classes that get relief.
#[derive(Component, Debug, Clone, Copy)]
pub struct PopulationRelief(pub Entity);
