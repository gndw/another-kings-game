//! A building a settlement has built (`settlements.ron` → `buildings`). What it is (ground,
//! production, storage) comes from its kind, `BuildingKind*`.

use std::collections::{BTreeMap, VecDeque};

use bevy_ecs::prelude::*;

use super::{BuildingKindBuildings, Coins, ConstructionOf, HouseholdJob, SettlementBuildings};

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

/// Back-reference to the sites where more of it are being built, the first ordered first. Maintained
/// automatically by bevy from [`ConstructionOf`]; never insert it by hand.
#[derive(Component, Debug)]
#[relationship_target(relationship = ConstructionOf)]
pub struct BuildingConstructions(Vec<Entity>);

impl BuildingConstructions {
    pub fn iter(&self) -> impl Iterator<Item = Entity> + '_ {
        self.0.iter().copied()
    }
}

/// Its workers today: how many households work here (`staffing_buildings`), out of how many it
/// needs. A building with none can't work; one short of workers does that share of a day's work.
/// The workers of a seasonal building stay while nothing grows.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BuildingStaff {
    pub assigned: u32,
    pub needed: u32,
}

impl BuildingStaff {
    /// The share of its workers it has, from 0 to 1; 1 if it needs none.
    pub fn share(&self) -> f32 {
        if self.needed == 0 { 1.0 } else { self.assigned as f32 / self.needed as f32 }
    }
}

/// Jobs it opens for a while when it has more to do than its own workers can (`opening_extra_jobs`), taken by
/// households without one. Only on carters' yards.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BuildingExtraJobs {
    /// How many there are, and how many are taken.
    pub open: u32,
    pub filled: u32,
    /// For how many more days it keeps them at least.
    pub days_left: u32,
}

/// How well its workers work today, 1 being a full day's work: the average of their `HouseholdEfficiency`
/// (`measuring_efficiency`). It scales what the building produces, moves
/// or ships in a day, and how well storehouses keep goods from rotting. One short of what it consumes
/// works that much less well (`consuming_resources`).
/// Only on buildings that produce, carters' yards, steward's offices, storehouses, markets and ports.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct BuildingEfficiency(pub f32);

/// How many goods it can handle today, and how many it has: a carters' yard by carting them between the
/// town's buildings, a market by selling them to the town's households. A steward's office handles carts
/// instead: how many of its kingdom's are on the road, out of how many it can direct. Only on those three;
/// renewed each day (`renewing_logistics`).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BuildingLogistics {
    /// Its kind's `BuildingKindLogistics` times its count, its share of workers and their efficiency; for a
    /// carters' yard, what the carts that are home move in a day (`BuildingKindCarts`).
    pub capacity: u32,
    pub used: u32,
}

impl BuildingLogistics {
    /// How many goods it can still handle today.
    pub fn left(&self) -> u32 {
        self.capacity.saturating_sub(self.used)
    }
}

/// How many of its carts are on the road to other towns and back (`Convoy*`), with their drivers. Only on
/// carters' yards. Goes up as they are sent (`Carters`) and down as they get home (`driving_convoys`).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BuildingCartsAway {
    /// All of them, those with goods to sell overseas (`ConvoyErrand::Export`) too.
    pub total: u32,
    pub exporting: u32,
}

/// What the carts moved today, by errand, in goods; together what its `BuildingLogistics` has used. Only on
/// carters' yards.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BuildingErrands {
    /// From the storehouses to the market's shelves (`stocking_markets`).
    pub market: u32,
    /// From the storehouses to buildings that consume something (`feeding_buildings`).
    pub supplies: u32,
    /// From the buildings that made them to the storehouses (`collecting_production`).
    pub collecting: u32,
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

/// What is on its way to its town's storehouses, amount by resource entity. Only next to `BuildingReserves`;
/// worked out each day by `assessing_demands`, and raised as carts are sent.
#[derive(Component, Debug, Clone, Default)]
pub struct BuildingExpected(pub BTreeMap<Entity, u32>);

/// What has rotted of each resource but is less than one whole good yet, so not lost so far, by resource entity.
/// Only on storage buildings (`rotting_stockpiles`).
#[derive(Component, Debug, Clone, Default)]
pub struct BuildingRot(pub BTreeMap<Entity, f32>);

/// What its town wants, amount by resource entity: how far its storehouses, with what is on its way to them,
/// are below the reserve it keeps (`BuildingReserves`). Only on the storage building that keeps its town's reserves;
/// worked out each day by `assessing_demands` and lowered as the steward sends carts.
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

/// What its town keeps in reserve, amount by resource entity: `BuildingKindReserveDays` days of
/// what it uses each day, on top of the longest a delivery can take. Only on the storage building that keeps them for its town; set by
/// `assessing_demands`. What the storehouses hold above it is surplus.
#[derive(Component, Debug, Clone, Default)]
pub struct BuildingReserves(pub BTreeMap<Entity, u32>);

/// What its town must keep before the kingdom sells any of it, amount by resource entity: like
/// `BuildingReserves`, but always enough to last until the next harvest, even while this one is
/// still coming in. Only next to `BuildingReserves`; set by `assessing_demands`.
#[derive(Component, Debug, Clone, Default)]
pub struct BuildingProvisions(pub BTreeMap<Entity, u32>);

/// The kingdom's money: the coins it holds, how many of each. Only on steward's offices; starts from
/// `treasury` in `settlements.ron`. Coins are not a resource: they take no room in storehouses. Pay from
/// and into it with `Coinage`.
#[derive(Component, Debug, Clone, PartialEq, Eq, Default)]
pub struct BuildingTreasury(pub Coins);

/// What the kingdom offers to sell and wants to buy today, set by its steward (`listing_offers`). On
/// steward's offices, where the other kingdoms' stewards read it (`trading_kingdoms`), and on ports,
/// for what is left to trade overseas (`trading_port`).
#[derive(Component, Debug, Clone, Default)]
pub struct BuildingMarket {
    pub supply: BTreeMap<Entity, u32>,
    pub demand: BTreeMap<Entity, u32>,
    /// How much of anything it also buys from other kingdoms to resell overseas: the cargo room its
    /// ports have to spare. 0 for a kingdom without a port, and on the ports themselves.
    pub resale: u32,
}

impl BuildingMarket {
    /// Take `amount` of `resource` off the list it is on.
    pub fn traded(&mut self, resource: Entity, amount: u32) {
        take(&mut self.supply, resource, amount);
        take(&mut self.demand, resource, amount);
    }
}

/// What a building holds of its own, amount by resource entity: what was delivered for it
/// to consume, and its output, until the carts collect it. Each resource up to its kind's
/// `BuildingKindInternalStorage` capacity times its count. A market's are its shelves, up to
/// `BuildingKindMarketplace::shelves_for`. Only on buildings that produce, consume or sell; starts empty, but for a market's
/// `shelves` in `settlements.ron`.
#[derive(Component, Debug, Clone, Default)]
pub struct BuildingInternalStorage(pub BTreeMap<Entity, u32>);

impl BuildingInternalStorage {
    pub fn get(&self, resource: Entity) -> u32 {
        self.0.get(&resource).copied().unwrap_or(0)
    }

    /// Whether it holds at least each `(resource, amount)`.
    pub fn holds(&self, needs: &[(Entity, u32)]) -> bool {
        needs.iter().all(|&(r, n)| self.get(r) >= n)
    }

    /// Put in up to `amount` of `resource`, as far as `capacity` (for that resource) allows;
    /// returns how much went in.
    pub fn put(&mut self, resource: Entity, amount: u32, capacity: u32) -> u32 {
        let put = amount.min(capacity.saturating_sub(self.get(resource)));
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

/// What reached its town's storehouses from elsewhere today, and what left them for other towns, kingdoms
/// or overseas, amounts by resource entity. Only next to `BuildingReserves`. Filled in as goods move
/// (`KingdomStores`); `recording_history` empties it into the history at the end of the day.
#[derive(Component, Debug, Clone, Default)]
pub struct BuildingDeliveries {
    /// From other towns of its kingdom.
    pub kingdom: BTreeMap<Entity, u32>,
    /// Bought from other kingdoms.
    pub abroad: BTreeMap<Entity, u32>,
    /// Bought overseas, through a port.
    pub overseas: BTreeMap<Entity, u32>,
    pub sent: BTreeMap<Entity, u32>,
}

/// Where goods that reach a town come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    Kingdom,
    Abroad,
    Overseas,
}

impl BuildingDeliveries {
    pub fn arrive(&mut self, resource: Entity, amount: u32, origin: Origin) {
        let from = match origin {
            Origin::Kingdom => &mut self.kingdom,
            Origin::Abroad => &mut self.abroad,
            Origin::Overseas => &mut self.overseas,
        };
        if amount > 0 {
            *from.entry(resource).or_default() += amount;
        }
    }

    pub fn leave(&mut self, resource: Entity, amount: u32) {
        if amount > 0 {
            *self.sent.entry(resource).or_default() += amount;
        }
    }
}

/// What it did on each of the last days, oldest first, up to a year of them. Starts from
/// `histories.ron`; a day is added at the end of each (`recording_history`). Only the UI reads it.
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
    /// What rotted in it, if it stores goods.
    pub rotted: BTreeMap<Entity, u32>,
    pub sold: BTreeMap<Entity, u32>,
    pub bought: BTreeMap<Entity, u32>,
    /// The money for what it sold and bought, in the smallest coin.
    pub earned: u64,
    pub spent: u64,
    /// The goods it handled out of how many it could: its `BuildingLogistics`, or a port's cargo.
    pub moved: BuildingLogistics,
    /// Its `BuildingEfficiency`, if it has one.
    pub efficiency: Option<f32>,
    /// How much more of each resource it held at its end than the day before (below 0: less), if it
    /// stores goods; only what changed.
    pub stock_change: BTreeMap<Entity, i64>,
    /// For the storage building that keeps its town's reserves: what the town received and sent.
    pub deliveries: BuildingDeliveries,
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
