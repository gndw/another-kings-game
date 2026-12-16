//! A building a settlement has built (`settlements.ron` → `buildings`). What it is (ground,
//! production, storage) comes from its kind, `BuildingKind*`.

use std::collections::{BTreeMap, VecDeque};

use bevy_ecs::prelude::*;

use super::{BuildingKindBuildings, Coins, HouseholdJob, SettlementBuildings};

/// The settlement that owns this building. Bevy mirrors it to [`SettlementBuildings`].
#[derive(Component, Debug)]
#[relationship(relationship_target = SettlementBuildings)]
pub struct BuildingSettlement(pub Entity);

/// What kind of building this is. Bevy mirrors it to [`BuildingKindBuildings`].
#[derive(Component, Debug)]
#[relationship(relationship_target = BuildingKindBuildings)]
pub struct BuildingOfKind(pub Entity);

/// How many of this kind the settlement has. Everything the kind does scales with it: acres,
/// workers, output, consumption, storage.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildingCount(pub u32);

/// Whether it is turned on (`enabled` in `settlements.ron`). Turned off, it does none of its work and uses up
/// nothing: its `BuildingEfficiency` is 0. Its workers keep their job and wage, and a steward's office still holds
/// the treasury. On every building.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildingEnabled(pub bool);

/// Back-reference to every household with a job here. Maintained automatically by bevy from
/// [`HouseholdJob`]; never insert it by hand.
#[derive(Component, Debug)]
#[relationship_target(relationship = HouseholdJob)]
pub struct BuildingHouseholds(Vec<Entity>);

impl BuildingHouseholds {
    pub fn iter(&self) -> impl Iterator<Item = Entity> + '_ {
        self.0.iter().copied()
    }
}

/// Its workers today: how many households work here (`staffing_buildings`), out of how many it
/// needs. A building with none can't work; one short of workers does that share of a day's work.
/// Each group of workers (a population class) does its own part of the work, which the others can't
/// do for it, such as the clerks' paperwork: the shares of the groups are multiplied, so a building
/// with half its clerks and half its peasants does a quarter of a day's work.
/// The workers of a seasonal building stay while nothing grows.
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct BuildingStaff {
    pub assigned: u32,
    pub needed: u32,
    /// Each group's share of its workers, multiplied; 1 if it needs none.
    pub groups_share: f32,
}

impl BuildingStaff {
    /// The share of a day's work its workers can do, from 0 to 1, as well as they are: its groups'
    /// shares multiplied; 1 if it needs none.
    pub fn share(&self) -> f32 {
        if self.needed == 0 { 1.0 } else { self.groups_share }
    }
}

/// How well its workers work today, 1 being a full day's work: the average `HouseholdHealth` of each
/// group of workers (a population class), multiplied (`measuring_efficiency`), so unhealthy clerks slow
/// down the peasants they keep the books for. It scales what the building produces
/// or sells in a day, and how well storehouses keep goods from rotting. One short of what it consumes
/// works that much less well (`consuming_resources`).
/// Only on buildings that produce, storehouses and markets.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct BuildingEfficiency(pub f32);

/// How much it can handle today, and how much it has: the goods a market sells to the town's households. Only on
/// markets; renewed each day (`renewing_logistics`).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BuildingLogistics {
    /// Its kind's `BuildingKindLogistics` times its count, its share of workers and their efficiency.
    pub capacity: u32,
    pub used: u32,
}

impl BuildingLogistics {
    /// How much it can still handle today.
    pub fn left(&self) -> u32 {
        self.capacity.saturating_sub(self.used)
    }
}

/// How much of what it consumes it had today, from 0 to 1: the smallest share of any need
/// (`consuming_resources`). Only on buildings whose kind consumes something.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct BuildingSupplied(pub f32);

/// Where the crop of a seasonal building stands. Only on buildings whose kind has a season.
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub enum BuildingCrop {
    /// Nothing grows: between harvest and sowing, or because it wasn't there to sow.
    #[default]
    Resting,
    /// `worked` is the full days of work done on it so far: a day with all its workers, all at
    /// efficiency 1, counts as 1.
    Growing { worked: f32 },
    /// It is being brought in, an equal part each day. `grown` is the share of a full
    /// crop it grew to, `days` how many days of the harvest have passed.
    Harvesting { grown: f32, days: u32 },
}

/// The staggered batches of a building that produces all year round. Each of its `BuildingCount`
/// takes `BuildingKindPerDays` to make a batch, but they don't finish together: their turns are
/// spread evenly over those days. Only on buildings whose kind has `BuildingKindPerDays`.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct BuildingCycle {
    /// The day of the cycle, from 1 to its length; 0 before the first day.
    pub day: u32,
    /// The work done on each of the last days, one full cycle of them, oldest first: 1 for a day
    /// with all its workers, all at efficiency 1.
    pub work: VecDeque<f32>,
}

impl BuildingCycle {
    /// A cycle of `per_days` already running, with all the work done so far.
    pub fn running(per_days: u32) -> Self {
        BuildingCycle { day: 0, work: vec![1.0; per_days as usize].into() }
    }

    /// Move on a day, on which `work` was done.
    pub fn advance(&mut self, work: f32) {
        self.day = self.day % self.work.len() as u32 + 1;
        self.work.pop_front();
        self.work.push_back(work);
    }

    /// The work done a day on average over the last cycle: the pace its batches come in at.
    pub fn pace(&self) -> f32 {
        self.work.iter().sum::<f32>() / self.work.len() as f32
    }

    /// How many of `count` buildings finish a batch `ahead` days from the current day (0: on it).
    /// Over a cycle each finishes exactly once.
    pub fn due(&self, count: u32, ahead: u32) -> u32 {
        let per_days = self.work.len() as u32;
        let day = (self.day + ahead + per_days - 1) % per_days;
        (day + 1) * count / per_days - day * count / per_days
    }

    /// The share of a full batch that one finished `ahead` days from now yields: the work done in the
    /// cycle up to then, if `work` is done each day from here on.
    pub fn share(&self, ahead: u32, work: f32) -> f32 {
        let done: f32 = self.work.iter().skip(ahead as usize).sum();
        (done + ahead as f32 * work) / self.work.len() as f32
    }
}

/// The goods a storage building holds, amount by resource entity: at most its capacity, all
/// resources together. Only on buildings whose kind has `BuildingKindCapacity`. Starts from its
/// `stockpile` in `settlements.ron`. A settlement's buildings draw on, and fill, the stockpiles of
/// its storage buildings in the order it lists them.
#[derive(Component, Debug, Clone, Default)]
pub struct BuildingStockpile(pub BTreeMap<Entity, u32>);

impl BuildingStockpile {
    /// Everything it holds, all resources together.
    pub fn total(&self) -> u32 {
        self.0.values().sum()
    }

    pub fn get(&self, resource: Entity) -> u32 {
        self.0.get(&resource).copied().unwrap_or(0)
    }

    /// Put in up to `amount` of `resource`, as far as `capacity` (all resources together)
    /// allows; returns how much went in.
    pub fn put(&mut self, resource: Entity, amount: u32, capacity: u32) -> u32 {
        let put = amount.min(capacity.saturating_sub(self.total()));
        if put > 0 {
            *self.0.entry(resource).or_default() += put;
        }
        put
    }

    /// Take out up to `amount` of `resource`; returns how much came out.
    pub fn take(&mut self, resource: Entity, amount: u32) -> u32 {
        take(&mut self.0, resource, amount)
    }
}

/// What has rotted or been lost of each resource but is less than one whole good yet, so not lost so far, by resource entity.
/// Only on storage buildings (`rotting_stockpiles`).
#[derive(Component, Debug, Clone, Default)]
pub struct BuildingRot(pub BTreeMap<Entity, f32>);

/// What its town wants, amount by resource entity: how far its storehouses
/// are below the reserve it keeps (`BuildingReserves`). Only on the storage building that keeps its town's reserves;
/// worked out each day by `assessing_demands`. Nothing fills it for now.
#[derive(Component, Debug, Clone, Default)]
pub struct BuildingDemands(pub BTreeMap<Entity, u32>);

/// What its town uses up each day, amounts by resource entity. Only on the storage building that keeps its
/// town's reserves; set by `assessing_demands`.
#[derive(Component, Debug, Clone, Default)]
pub struct BuildingNeeds {
    /// What its households can buy with their wages.
    pub households: BTreeMap<Entity, u32>,
    /// What its buildings consume.
    pub buildings: BTreeMap<Entity, u32>,
}

impl BuildingNeeds {
    /// Both together.
    pub fn total(&self) -> BTreeMap<Entity, u32> {
        let mut total = self.households.clone();
        for (&r, &n) in &self.buildings {
            *total.entry(r).or_default() += n;
        }
        total
    }
}

/// How many days of its town's needs are kept in the storehouses, on top of the days until the next harvest
/// for a resource that comes by season. Below that, the shortfall is its town's demand (`BuildingDemands`);
/// above it, the rest is surplus. Each town has its own, starting from `reserve_days` in `settlements.ron`. Only
/// on the storage building that keeps its town's reserves; every settlement has exactly one.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildingReserveDays(pub u32);

/// What its town keeps in reserve, amount by resource entity: `BuildingReserveDays` days of
/// what it uses each day. Only on the storage building that keeps them for its town; set by
/// `assessing_demands`. What the storehouses hold above it is surplus.
#[derive(Component, Debug, Clone, Default)]
pub struct BuildingReserves(pub BTreeMap<Entity, u32>);

/// What its town needs until the next harvest and is kept indoors first (`overflow`), amount by resource entity: like
/// `BuildingReserves`, but always enough to last until the next harvest, even while this one is
/// still coming in. Only next to `BuildingReserves`; set by `assessing_demands`.
#[derive(Component, Debug, Clone, Default)]
pub struct BuildingProvisions(pub BTreeMap<Entity, u32>);

/// How its room is split: the percentage of its capacity kept for each resource alone, by resource entity. What is
/// left is shared by all goods, also by those that outgrow their own room (`overflow`). Together never above 100;
/// empty, everything is shared. Set by the player. Only on the storage building that keeps its town's reserves.
#[derive(Component, Debug, Clone, PartialEq, Eq, Default)]
pub struct BuildingStorageShares(pub BTreeMap<Entity, u32>);

impl BuildingStorageShares {
    pub fn percent(&self, resource: Entity) -> u32 {
        self.0.get(&resource).copied().unwrap_or(0)
    }

    /// The room kept for `resource` alone, out of `capacity`.
    pub fn room(&self, resource: Entity, capacity: u32) -> u32 {
        (capacity as u64 * self.percent(resource) as u64 / 100) as u32
    }

    /// Keep `percent` for `resource`, or as much of it as the others leave.
    pub fn set(&mut self, resource: Entity, percent: u32) {
        self.0.remove(&resource);
        let percent = percent.min(100 - self.0.values().sum::<u32>());
        if percent > 0 {
            self.0.insert(resource, percent);
        }
    }
}

/// The kingdom's money: the coins it holds, how many of each. Only on steward's offices; starts from
/// `treasury` in `settlements.ron`. Coins are not a resource: they take no room in storehouses. Pay from
/// and into it with `Coinage`.
#[derive(Component, Debug, Clone, PartialEq, Eq, Default)]
pub struct BuildingTreasury(pub Coins);

/// What it did on each of the last days, oldest first, up to a year of them. Starts empty;
/// a day is added at the end of each (`recording_history`). Only the UI reads it.
#[derive(Component, Debug, Clone, Default)]
pub struct BuildingHistory {
    pub days: VecDeque<BuildingDay>,
    /// What it held at the end of the last day, if it stores goods, to tell what changes on the next.
    pub held: BTreeMap<Entity, u32>,
}

impl BuildingHistory {
    /// Add a day, keeping the last `limit`.
    pub fn push(&mut self, day: BuildingDay, limit: usize) {
        self.days.push_back(day);
        while self.days.len() > limit {
            self.days.pop_front();
        }
    }

    /// The last `days` days, or as many as there are.
    pub fn last(&self, days: usize) -> impl Iterator<Item = &BuildingDay> + Clone {
        self.days.iter().skip(self.days.len().saturating_sub(days))
    }
}

/// What a building did on one day, amounts by resource entity.
#[derive(Debug, Clone, Default)]
pub struct BuildingDay {
    pub produced: BTreeMap<Entity, u32>,
    pub consumed: BTreeMap<Entity, u32>,
    /// What rotted in it or was lost for lack of room, if it stores goods.
    pub rotted: BTreeMap<Entity, u32>,
    pub sold: BTreeMap<Entity, u32>,
    /// What wagons took out of it to other towns, and brought into it from them, if it keeps its town's reserves.
    pub exported: BTreeMap<Entity, u32>,
    pub imported: BTreeMap<Entity, u32>,
    /// The money for what it sold, in the smallest coin.
    pub earned: u64,
    /// How much it handled out of how much it could: its `BuildingLogistics`.
    pub moved: BuildingLogistics,
    /// Its `BuildingEfficiency`, if it has one.
    pub efficiency: Option<f32>,
    /// How much more of each resource it held at its end than the day before (below 0: less), if it
    /// stores goods; only what changed.
    pub stock_change: BTreeMap<Entity, i64>,
}

pub(super) fn take(goods: &mut BTreeMap<Entity, u32>, resource: Entity, amount: u32) -> u32 {
    let Some(have) = goods.get_mut(&resource) else { return 0 };
    let took = amount.min(*have);
    *have -= took;
    if *have == 0 {
        goods.remove(&resource);
    }
    took
}
