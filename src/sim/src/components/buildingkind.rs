//! A kind of building from `buildings.ron` (farm, storehouse…): what can be built, not a building
//! that stands somewhere (those are `Building*`). Its base values are level 1; its upgrades
//! (levels 2 and up) multiply them.
//!
//! Which components a kind has says what it does, so systems pick kinds by querying for them:
//! `BuildingKindGround` + `BuildingKindAcres` if it needs ground, `BuildingKindProduces` if it
//! produces, `BuildingKindConsumes` if it consumes, `BuildingKindCapacity` if it stores.

use bevy_ecs::prelude::*;

use super::{BuildingOfKind, GroundBuildingKinds, ResourceAmount};

/// Stable id from `buildings.ron` (e.g. `"iron_mine"`).
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct BuildingKindId(pub String);

#[derive(Component, Debug, Clone)]
pub struct BuildingKindName(pub String);

/// The ground this kind of building stands on, if it needs one. Bevy mirrors it to
/// [`GroundBuildingKinds`].
#[derive(Component, Debug)]
#[relationship(relationship_target = GroundBuildingKinds)]
pub struct BuildingKindGround(pub Entity);

/// Acres of its ground it takes at level 1. Only on kinds that need ground.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindAcres(pub u32);

/// What it produces each month at level 1. Only on kinds that produce; never empty.
#[derive(Component, Debug, Clone)]
pub struct BuildingKindProduces(pub Vec<ResourceAmount>);

/// What it consumes each month at level 1 (food for its workers). Only on kinds that consume;
/// never empty.
#[derive(Component, Debug, Clone)]
pub struct BuildingKindConsumes(pub Vec<ResourceAmount>);

/// How much it can store at level 1, all resources together. Only on storage kinds.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindCapacity(pub u32);

/// What it costs to build (which gives level 1).
#[derive(Component, Debug, Clone, Default)]
pub struct BuildingKindCost(pub Vec<ResourceAmount>);

/// Its upgrades: levels 2 and up, in order. Empty if it cannot be upgraded.
#[derive(Component, Debug, Clone, Default)]
pub struct BuildingKindUpgrades(pub Vec<BuildingKindUpgrade>);

/// One upgrade (one level from 2 up): how it scales the base values, and what it costs.
#[derive(Debug, Clone)]
pub struct BuildingKindUpgrade {
    pub name: String,
    pub multipliers: LevelMultipliers,
    /// What it costs to reach this level from the one below.
    pub cost: Vec<ResourceAmount>,
}

/// How a level scales a kind's base values. Level 1 is [`LevelMultipliers::BASE`]. A multiplier
/// a kind has no use for (acres for a storehouse) stays 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelMultipliers {
    pub acres: f32,
    pub output: f32,
    pub consumes: f32,
    pub capacity: f32,
}

impl LevelMultipliers {
    pub const BASE: LevelMultipliers = LevelMultipliers { acres: 1.0, output: 1.0, consumes: 1.0, capacity: 1.0 };
}

/// `amount` times `multiplier`, rounded to a whole number.
pub fn scale(amount: u32, multiplier: f32) -> u32 {
    (amount as f32 * multiplier).round() as u32
}

impl BuildingKindUpgrades {
    /// The highest level: 1, plus one per upgrade.
    pub fn max_level(&self) -> u32 {
        1 + self.0.len() as u32
    }

    /// The upgrade that reached `level`; `None` for level 1 and for levels it doesn't have.
    pub fn upgrade(&self, level: u32) -> Option<&BuildingKindUpgrade> {
        self.0.get((level as usize).checked_sub(2)?)
    }

    /// The multipliers at `level` (from 1), or `None` past the highest level.
    pub fn multipliers(&self, level: u32) -> Option<LevelMultipliers> {
        match level {
            0 => None,
            1 => Some(LevelMultipliers::BASE),
            _ => self.upgrade(level).map(|u| u.multipliers),
        }
    }

    /// The name of `level`: "Level 1" for the base, else its upgrade's name.
    pub fn level_name(&self, level: u32) -> Option<String> {
        match level {
            1 => Some("Level 1".to_string()),
            _ => self.upgrade(level).map(|u| u.name.clone()),
        }
    }
}

/// Back-reference to every building of this kind.
/// Maintained automatically by bevy from [`BuildingOfKind`]; never insert it by hand.
#[derive(Component, Debug)]
#[relationship_target(relationship = BuildingOfKind)]
pub struct BuildingKindBuildings(Vec<Entity>);
