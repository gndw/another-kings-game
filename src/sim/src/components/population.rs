//! A population class from `populations.ron` (peasant…): the kind of households that work buildings.

use bevy_ecs::prelude::*;

/// Stable id from `populations.ron` (e.g. `"peasant"`); what `buildings.ron` refers to.
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct PopulationId(pub String);

#[derive(Component, Debug, Clone)]
pub struct PopulationName(pub String);

/// How households of this class live (lifestyle entities).
#[derive(Component, Debug, Clone, Copy)]
pub struct PopulationLifestyles {
    /// The lifestyle one takes up when it gets a job.
    pub with_job: Entity,
    /// The lifestyle of one without a job.
    pub without_job: Entity,
}
