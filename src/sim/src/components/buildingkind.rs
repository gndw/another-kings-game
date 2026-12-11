//! A kind of building from `buildings.ron` (farm, storehouse…): what can be built, not a building
//! that stands somewhere (those are `Building*`). Its base values are level 1; its upgrades
//! (levels 2 and up) multiply them.
//!
//! Which components a kind has says what it does, so systems pick kinds by querying for them:
//! `BuildingKindGround` + `BuildingKindAcres` if it needs ground, `BuildingKindProduces` if it
//! produces, `BuildingKindConsumes` if it consumes, `BuildingKindWorkers` if it has workers,
//! `BuildingKindInternalStorage` if it holds goods of its own, `BuildingKindCapacity` if it
//! stores for the settlement, `BuildingKindAdministration` (+ `BuildingKindReserveDays`) if it
//! runs the settlement, `BuildingKindStewardship` if it runs a kingdom's trade.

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

/// What it produces each day at level 1. Only on kinds that produce; never empty.
#[derive(Component, Debug, Clone)]
pub struct BuildingKindProduces(pub Vec<ResourceAmount>);

/// What it consumes each day at level 1 (food for its workers). Only on kinds that consume;
/// never empty.
#[derive(Component, Debug, Clone)]
pub struct BuildingKindConsumes(pub Vec<ResourceAmount>);

/// Who works it at level 1: groups of a population class and how many, drawn each day from its
/// settlement's workforce. Workers eat as part of the population, not as the building. Only on
/// kinds that have workers; never empty.
#[derive(Component, Debug, Clone)]
pub struct BuildingKindWorkers(pub Vec<WorkerGroup>);

/// Some workers of one population class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkerGroup {
    /// The population class entity.
    pub population: Entity,
    pub count: u32,
}

/// What it can hold of its own at level 1, as (resource, capacity): room for what it needs and
/// what it produces in a day. Food is delivered into it and output is made into it; only the
/// resources listed fit. Only on kinds that have internal storage; never empty.
#[derive(Component, Debug, Clone)]
pub struct BuildingKindInternalStorage(pub Vec<ResourceAmount>);

impl BuildingKindInternalStorage {
    /// How much of `resource` it holds at level multipliers `m`; 0 for resources not listed.
    pub fn capacity(&self, resource: Entity, m: LevelMultipliers) -> u32 {
        self.0.iter().find(|a| a.resource == resource).map_or(0, |a| scale(a.amount, m.internal_storage))
    }
}

/// Marks the kind that runs a settlement (the town administration): it collects what the
/// settlement's buildings produce and decides where it goes, and each day feeds the buildings
/// from the storehouses. Every settlement has exactly one.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindAdministration;

/// How many days of its town's needs the administration keeps in the storehouses. Below that, the
/// shortfall is its town's demand (`BuildingDemands`); above it, the rest is surplus the kingdom's
/// steward may ship elsewhere. Only on `BuildingKindAdministration` kinds.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindReserveDays(pub u32);

/// The most of its town's storehouse capacity (0 to 1) the administration lets goods the town
/// keeps no reserve of (stone, ore, livestock, while nothing uses them) fill, so they never crowd
/// out the food and fuel the town and its kingdom need. Only on `BuildingKindAdministration` kinds.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindUnneededGoodsShare(pub f32);

/// Marks the kind that runs a kingdom's trade (the steward's office): each day it ships goods
/// from towns with a surplus to towns that demand them, within its kingdom. Only a kingdom's
/// capital has one, and every capital does.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindStewardship;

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
    pub workers: f32,
    pub internal_storage: f32,
    pub capacity: f32,
}

impl LevelMultipliers {
    pub const BASE: LevelMultipliers = LevelMultipliers { acres: 1.0, output: 1.0, consumes: 1.0, workers: 1.0, internal_storage: 1.0, capacity: 1.0 };

    /// These multipliers for `count` buildings: everything scales with how many there are.
    pub fn times(self, count: u32) -> LevelMultipliers {
        let n = count as f32;
        LevelMultipliers {
            acres: self.acres * n,
            output: self.output * n,
            consumes: self.consumes * n,
            workers: self.workers * n,
            internal_storage: self.internal_storage * n,
            capacity: self.capacity * n,
        }
    }
}

/// What a building consumes each day at multipliers `m` (its level and count): its kind's
/// `consumes`, scaled. Its workers eat as part of the settlement's population, not here.
pub fn daily_needs(consumes: Option<&BuildingKindConsumes>, m: LevelMultipliers) -> Vec<(Entity, u32)> {
    consumes
        .map(|c| c.0.iter().map(|a| (a.resource, scale(a.amount, m.consumes))).filter(|&(_, n)| n > 0).collect())
        .unwrap_or_default()
}

/// How many workers of each class a building needs at multipliers `m` (its level and count).
pub fn workers_needed(workers: Option<&BuildingKindWorkers>, m: LevelMultipliers) -> Vec<(Entity, u32)> {
    workers.map(|w| w.0.iter().map(|g| (g.population, scale(g.count, m.workers))).collect()).unwrap_or_default()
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

    /// The multipliers for `count` buildings at `level`, or `None` past the highest level.
    pub fn scaled(&self, level: u32, count: u32) -> Option<LevelMultipliers> {
        self.multipliers(level).map(|m| m.times(count))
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
