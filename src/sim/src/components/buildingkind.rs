//! A kind of building from `buildings.ron` (farm, storehouse…): what can be built, not a building
//! that stands somewhere (those are `Building*`). Its values are for one building; a settlement's
//! building has a `BuildingCount` of them, and everything scales with that.
//!
//! Which components a kind has says what it does, so systems pick kinds by querying for them:
//! `BuildingKindGround` + `BuildingKindAcres` if it needs ground, `BuildingKindProduces` if it
//! produces, `BuildingKindConsumes` if it consumes, `BuildingKindWorkers` if it has workers,
//! `BuildingKindInternalStorage` if it holds goods of its own, `BuildingKindCapacity` if it
//! stores for the settlement (+ `BuildingKindReserveDays` if it keeps its reserves), `BuildingKindCarts`
//! if it has carts, `BuildingKindMarketplace` if it sells to households, `BuildingKindStewardship` if it
//! runs a kingdom's trade.

use std::collections::BTreeMap;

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

    /// How many more workers `count` buildings may take on for a while (`BuildingExtraJobs`).
    pub fn extra(&self, count: u32) -> u32 {
        self.0.iter().map(|g| g.extra * count).sum()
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
    /// How many more it may take on for a while when there is too much to do.
    pub extra: u32,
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

/// The carts of a carters' yard: they carry goods between a town's buildings, and to and from other towns. One for each worker.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindCarts {
    /// How many goods one takes at a time, driven by a worker of efficiency 1.
    pub load: u32,
    /// How many times a day one goes back and forth within its town.
    pub trips_per_day: u32,
    /// When its own carts would need longer than this to collect what waits, it takes on extra workers, each
    /// with a cart.
    pub clear_within_days: u32,
    /// For how many days it keeps them at least.
    pub hire_for_days: u32,
    /// The share of its own carts, from 0 to 1, that never leave town.
    pub home_share: f32,
    /// The share of those that may leave which may take goods to a port to sell; the rest are kept for what
    /// the kingdom needs.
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

/// The most of its town's storehouse capacity (0 to 1) that goods the town
/// keeps no reserve of (stone, ore, livestock, while nothing uses them) may fill, so they never crowd
/// out the food and fuel the town and its kingdom need. Only next to `BuildingKindReserveDays`.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindUnneededGoodsShare(pub f32);

/// Marks the kind that runs a kingdom's trade (the steward's office): each day it sends carts
/// from towns with a surplus to towns that demand it, and to other kingdoms for what its own lacks. Only a kingdom's
/// capital has one, and every capital does.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindStewardship;

/// Where a town's households buy what they need (the market), off its shelves, which carts fill from the
/// storehouses. Not to be confused with `BuildingMarket`, what a kingdom offers other kingdoms.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindMarketplace {
    /// How many goods the shelves of one hold, all resources together.
    pub shelves: u32,
}

impl BuildingKindMarketplace {
    /// How much of each resource the shelves of `count` markets hold when full: split the way the town's
    /// households use them (`daily`, amounts by resource entity).
    pub fn shelves_for(&self, count: u32, daily: &BTreeMap<Entity, u32>) -> Vec<(Entity, u32)> {
        let total: u32 = daily.values().sum();
        let room = self.shelves * count;
        daily.iter().map(|(&r, &n)| (r, (room as f64 * n as f64 / total.max(1) as f64).round() as u32)).collect()
    }
}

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
