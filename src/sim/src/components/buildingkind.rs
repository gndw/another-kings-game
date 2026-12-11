//! A kind of building from `buildings.ron` (farm, quarry…): what can be built, not a building
//! that stands somewhere (those are `Building*`).

use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

use super::{BuildingOfKind, GroundBuildingKinds, ResourceBuildingKinds};

/// Stable id from `buildings.ron` (e.g. `"iron_mine"`).
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct BuildingKindId(pub String);

#[derive(Component, Debug, Clone)]
pub struct BuildingKindName(pub String);

/// The ground this kind of building stands on. Bevy mirrors it to [`GroundBuildingKinds`].
#[derive(Component, Debug)]
#[relationship(relationship_target = GroundBuildingKinds)]
pub struct BuildingKindGround(pub Entity);

/// The resource this kind of building produces. Bevy mirrors it to [`ResourceBuildingKinds`].
#[derive(Component, Debug)]
#[relationship(relationship_target = ResourceBuildingKinds)]
pub struct BuildingKindProduces(pub Entity);

/// Base size and output, which each level multiplies.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindBase {
    /// Acres of its ground it takes.
    pub acres: u32,
    /// How much it produces each month.
    pub output: u32,
}

impl BuildingKindBase {
    /// Acres taken at `level`, rounded.
    pub fn acres_at(&self, level: &BuildingKindLevel) -> u32 {
        (self.acres as f32 * level.acres_multiplier).round() as u32
    }

    /// Monthly output at `level`, rounded.
    pub fn output_at(&self, level: &BuildingKindLevel) -> u32 {
        (self.output as f32 * level.output_multiplier).round() as u32
    }
}

/// Back-reference to every building of this kind.
/// Maintained automatically by bevy from [`BuildingOfKind`]; never insert it by hand.
#[derive(Component, Debug)]
#[relationship_target(relationship = BuildingOfKind)]
pub struct BuildingKindBuildings(Vec<Entity>);

/// Its levels, from level 1 up; the last is the highest. Never empty.
#[derive(Component, Debug, Clone)]
pub struct BuildingKindLevels(pub Vec<BuildingKindLevel>);

impl BuildingKindLevels {
    /// Level `level`, counting from 1.
    pub fn get(&self, level: u32) -> Option<&BuildingKindLevel> {
        self.0.get((level as usize).checked_sub(1)?)
    }
}

/// One level of a building kind, as written in `buildings.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuildingKindLevel {
    pub name: String,
    /// Acres taken: base `acres` times this.
    pub acres_multiplier: f32,
    /// Monthly output: base `output` times this.
    pub output_multiplier: f32,
}
