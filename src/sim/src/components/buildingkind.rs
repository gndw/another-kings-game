//! A kind of building from `buildings.ron` (farm, storehouse…): what can be built, not a building
//! that stands somewhere (those are `Building*`). Its values are for one building; a settlement's
//! building has a `BuildingCount` of them, and everything scales with that.
//!
//! Which components a kind has says what it does, so systems pick kinds by querying for them:
//! `BuildingKindGround` + `BuildingKindAcres` if it needs ground, `BuildingKindProduces` if it
//! produces, `BuildingKindConsumes` if it consumes, `BuildingKindWorkers` if it has workers,
//! `BuildingKindInternalStorage` if it holds goods of its own, `BuildingKindCapacity` if it
//! stores for the settlement, `BuildingKindAdministration` (+ `BuildingKindReserveDays`) if it
//! runs the settlement, `BuildingKindStewardship` if it runs a kingdom's trade.

use bevy_ecs::prelude::*;

use crate::resources::YearDay;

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

/// Acres of its ground it takes. Only on kinds that need ground.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindAcres(pub u32);

/// What it produces at a time, with all the work done: a batch every `BuildingKindPerDays` (see `BuildingCycle`), or a
/// harvest a year if it has a `BuildingKindSeason`. Only on kinds that produce; never empty.
#[derive(Component, Debug, Clone)]
pub struct BuildingKindProduces(pub Vec<ResourceAmount>);

/// How many days it takes one building to make a batch and bring it into town. Only on kinds that produce all
/// year round.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindPerDays(pub u32);

/// When it sows and harvests, the same dates every year. Only on kinds that produce by season.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindSeason {
    pub sow: YearDay,
    /// The first day of the harvest.
    pub harvest: YearDay,
    /// How many days it takes to bring the crop in.
    pub harvest_days: u32,
}

/// What it consumes each day to work. Only on kinds that consume;
/// never empty.
#[derive(Component, Debug, Clone)]
pub struct BuildingKindConsumes(pub Vec<ResourceAmount>);

/// Who works it: groups of a population class and how many households of it (one worker each), from
/// its settlement. They live on their wages, not on what the building consumes. Only on kinds that
/// have workers; never empty.
#[derive(Component, Debug, Clone)]
pub struct BuildingKindWorkers(pub Vec<WorkerGroup>);

impl BuildingKindWorkers {
    /// What one worker of a population class is paid a day, in the smallest coin.
    pub fn wage(&self, population: Entity) -> u64 {
        self.0.iter().find(|g| g.population == population).map_or(0, |g| g.wage)
    }
}

/// Some workers of one population class, one from each household.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkerGroup {
    /// What each is paid a day, in the smallest coin.
    pub wage: u64,
    /// The population class entity.
    pub population: Entity,
    pub count: u32,
}

/// What it can hold of its own, as (resource, capacity): always room for one batch or harvest
/// of what it produces, made as efficiently as any lifestyle allows, and a day of what it consumes (set from those when spawned, not listed in `buildings.ron`). Output is
/// made into it and what it consumes is delivered into it; nothing else fits. Only on kinds that
/// produce or consume; never empty.
#[derive(Component, Debug, Clone)]
pub struct BuildingKindInternalStorage(pub Vec<ResourceAmount>);

impl BuildingKindInternalStorage {
    /// How much of `resource` `count` of them hold; 0 for resources it has no room for.
    pub fn capacity(&self, resource: Entity, count: u32) -> u32 {
        self.0.iter().find(|a| a.resource == resource).map_or(0, |a| a.amount * count)
    }
}

/// Marks the kind that runs a settlement (the town administration): it collects what the
/// settlement's buildings produce and decides where it goes, and each day feeds the buildings
/// from the storehouses. Every settlement has exactly one.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindAdministration;

/// How many days of its town's needs the administration keeps in the storehouses, on top of the days
/// until the next harvest for a resource that comes by season. Below half of that, the
/// shortfall is its town's demand (`BuildingDemands`) until it is filled; above it, the rest is surplus the kingdom's
/// steward may ship elsewhere. Only on `BuildingKindAdministration` kinds.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindReserveDays(pub u32);

/// How many goods one can move a day, with all its workers at efficiency 1. Only on
/// `BuildingKindAdministration`, `BuildingKindStewardship` and `BuildingKindMarketplace` kinds.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindLogistics(pub u32);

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

/// Marks the kind where a town's households buy what they need from its storehouses (the market). Not to
/// be confused with `BuildingMarket`, what a kingdom offers other kingdoms.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindMarketplace;

/// Trades overseas for its kingdom. Only on ports. The shares are of `ResourcePrice`; selling below
/// and buying above it makes neighbours the better partners, and keeps reselling from paying forever.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindPort {
    /// How many goods one port can ship a day, in and out together, with all its workers at efficiency 1.
    pub cargo_per_day: u32,
    pub sells_at: f64,
    pub buys_at: f64,
    /// What it pays other kingdoms for goods it resells.
    pub resale_at: f64,
}

impl BuildingKindPort {
    /// The goods `count` ports can ship today, for the share of a full day's `work` they get done.
    pub fn cargo(&self, count: u32, work: f32) -> u32 {
        scale(self.cargo_per_day * count, work)
    }
}

/// How much it can store, all resources together. Only on storage kinds.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindCapacity(pub u32);

/// What it costs to build.
#[derive(Component, Debug, Clone, Default)]
pub struct BuildingKindCost(pub Vec<ResourceAmount>);

/// What `count` buildings consume each day: their kind's `consumes`. Their workers'
/// households buy their own food, which isn't counted here.
pub fn daily_needs(consumes: Option<&BuildingKindConsumes>, count: u32) -> Vec<(Entity, u32)> {
    consumes.map(|c| c.0.iter().map(|a| (a.resource, a.amount * count)).collect()).unwrap_or_default()
}

/// How many workers of each class `count` buildings need.
pub fn workers_needed(workers: Option<&BuildingKindWorkers>, count: u32) -> Vec<(Entity, u32)> {
    workers.map(|w| w.0.iter().map(|g| (g.population, g.count * count)).collect()).unwrap_or_default()
}

/// `amount` times `share`, rounded to a whole number.
pub fn scale(amount: u32, share: f32) -> u32 {
    (amount as f32 * share).round() as u32
}

/// Back-reference to every building of this kind.
/// Maintained automatically by bevy from [`BuildingOfKind`]; never insert it by hand.
#[derive(Component, Debug)]
#[relationship_target(relationship = BuildingOfKind)]
pub struct BuildingKindBuildings(Vec<Entity>);
