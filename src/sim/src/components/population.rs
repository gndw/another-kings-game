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

/// How many days its households' health takes to fall (`decline`) and to rise (`recovery`): each
/// day it moves 1/days of the way to what today allows.
#[derive(Component, Debug, Clone, Copy)]
pub struct PopulationHealthDays {
    pub decline: u32,
    pub recovery: u32,
}

impl PopulationLifestyles {
    /// The least efficient: how one lives that can't afford any other.
    pub fn worst(&self) -> Option<Entity> {
        self.0.last().copied()
    }
}
