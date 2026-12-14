//! A kind of building from `buildings.ron` (farm, storehouse…): what can be built, not a building
//! that stands somewhere (those are `Building*`). Its values are for one building; a settlement's
//! building has a `BuildingCount` of them, and everything scales with that.
//!
//! Which components a kind has says what it does, so systems pick kinds by querying for them:
//! `BuildingKindGround` + `BuildingKindAcres` if it needs ground, `BuildingKindProduces` if it
//! produces, `BuildingKindConsumes` if it consumes, `BuildingKindWorkers` if it has workers,
//! `BuildingKindCapacity` + `BuildingKindOverflowLoss` if it stores for the settlement (+ `BuildingKindReserveDays` if it keeps its reserves), `BuildingKindCarts`
//! if it has carts, `BuildingKindMarketplace` if it sells to households, `BuildingKindStewardship` if it
//! runs a kingdom's trade.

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

/// The carts of a carters' yard, which carry goods to and from other towns. One for each worker.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindCarts {
    /// How many goods one takes at a time, driven by a worker of efficiency 1.
    pub load: u32,
    /// The share of them, from 0 to 1, that may take goods to a port to sell; the rest are kept for what the
    /// kingdom needs.
    pub export_share: f32,
}

/// How many days of its town's needs are kept in the storehouses, on top of the days until the
/// next harvest for a resource that comes by season. Below half of that, the
/// shortfall is its town's demand (`BuildingDemands`) until it is filled; above it, the rest is surplus the kingdom's
/// steward may ship elsewhere. Only on the kind of storage building that keeps a town's reserves; every
/// settlement has exactly one.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindReserveDays(pub u32);

/// How much one can handle, with all its workers at efficiency 1: the goods a market sells a day, or the carts
/// on the road a steward's office can direct at once. Only on `BuildingKindMarketplace` and `BuildingKindStewardship` kinds.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindLogistics(pub u32);

/// The share, from 0 to 1, of what doesn't fit in it that is lost each day, to weather, vermin and thieves, whatever
/// the goods. Only next to `BuildingKindCapacity`.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindOverflowLoss(pub f32);

/// Marks the kind that runs a kingdom's trade (the steward's office): each day it sends carts
/// from towns with a surplus to towns that demand it, and to other kingdoms for what its own lacks. Only a kingdom's
/// capital has one, and every capital does.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindStewardship;

/// Marks where a town's households buy what they need (the market), straight from the storehouses. Not to be
/// confused with `BuildingMarket`, what a kingdom offers other kingdoms.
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

/// How much it can store, all resources together. It takes in more than that, but what doesn't fit is soon lost
/// (`BuildingKindOverflowLoss`). Only on storage kinds.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindCapacity(pub u32);

/// A line or two for the player on what it is for.
#[derive(Component, Debug, Clone)]
pub struct BuildingKindDescription(pub String);

/// What it takes to build one (a `Construction*`).
#[derive(Component, Debug, Clone)]
pub struct BuildingKindConstruction {
    /// How many days it takes with all its builders at efficiency 1.
    pub days: u32,
    /// Who builds it, and what each is paid a day.
    pub workers: Vec<WorkerGroup>,
    /// What must be there before they start.
    pub materials: Vec<ResourceAmount>,
}

impl BuildingKindConstruction {
    /// How many builders one site needs, of any class.
    pub fn builders(&self) -> u32 {
        self.workers.iter().map(|g| g.count).sum()
    }

    /// What one builder of a population class is paid a day, in the smallest coin.
    pub fn wage(&self, population: Entity) -> u64 {
        self.workers.iter().find(|g| g.population == population).map_or(0, |g| g.wage)
    }
}

/// Marks the kinds the player can build more of.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindBuildable;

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
