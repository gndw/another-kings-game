//! Buildings as the UI sees them: a settlement's buildings (`BuildingView`, in the settlement
//! views), and short references to kinds of building (`BuildingKindRefView`, in the ground views).

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use crate::resources::{Calendar, GameDate};
use crate::systems::{overflow, rot_speed};
use super::supplyview::pace_a_day;
use super::{CoinsView, ResourceAmountView, ResourceRefView, StockpileView};

/// A short reference to a kind of building, with what it produces.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingKindRefView {
    pub id: String,
    pub name: String,
    /// Empty for storage.
    pub produces: Vec<ResourceRefView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingView {
    pub kind: BuildingKindRefView,
    /// The id of the ground it stands on; `None` if it needs none.
    pub ground_id: Option<String>,
    /// How many of them the settlement has; every amount here is for all of them together.
    pub count: u32,
    /// Whether it is turned on; turned off, it does none of its work.
    pub enabled: bool,
    /// Acres of its ground it takes; `None` if it needs no ground.
    pub acres: Option<u32>,
    /// How much it stores; `None` if it stores nothing.
    pub capacity: Option<u32>,
    /// What it holds now, out of `capacity`; `None` if it stores nothing.
    pub stockpile: Option<StockpileView>,
    /// How many times as fast goods rot in it as they would with all its workers at efficiency 1; `None` if it
    /// stores nothing.
    pub rot_speed: Option<f32>,
    /// What is lost a day of the goods that don't fit in it; empty if all do.
    pub overflow_losses: Vec<ResourceAmountView>,
    /// For the storage building that keeps its town's reserves: what the town wants from the rest of the
    /// kingdom (how far its storehouses are below them). Empty otherwise.
    pub demands: Vec<ResourceAmountView>,
    /// For the same building: the policy on how many days of its needs the town keeps. `None` elsewhere.
    pub reserve: Option<ReserveView>,
    /// For the same building: the policy on how its room is split, every resource in `resources.ron` order. Empty elsewhere.
    pub storage_shares: Vec<StorageShareView>,
    /// Whether it is the market, where the town's households buy what they need.
    pub retails: bool,
    /// Whether it is the trading hall, which shows what every town is short of.
    pub trades: bool,
    /// For the Carters' Yard: its wagons and what they do. `None` elsewhere.
    pub wagons: Option<WagonsView>,
    /// The coins the kingdom holds, in the steward's office; `None` elsewhere.
    pub treasury: Option<Vec<CoinsView>>,
    /// What it is producing; `None` if it produces nothing.
    pub production: Option<ProductionView>,
    /// How much of what it consumes it had today, from 0 to 1; `None` if it consumes nothing.
    pub supplied: Option<f32>,
    /// Who works it: how many of each class it needs, and has today.
    pub workers: Vec<WorkersView>,
    /// How many workers it got today, out of how many it needs.
    pub staff_assigned: u32,
    pub staff_needed: u32,
    /// What it is for.
    pub description: String,
}

/// The wagons of a Carters' Yard.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WagonsView {
    pub count: u32,
    /// How much each carries.
    pub capacity: u32,
    /// How many it has the carters for, if it is on.
    pub usable: u32,
    /// How many are on the road.
    pub out: u32,
    /// How full they went on their last trips, from 0 to 1, on average; `None` before any trip.
    pub filled: Option<f32>,
}

impl WagonsView {
    /// The wagons of the yard `yard`, each carrying `capacity`.
    fn of(world: &World, yard: Entity, capacity: u32) -> Self {
        let b = world.entity(yard);
        let share = b.get::<BuildingStaff>().map_or(0.0, |s| s.share());
        let on = b.get::<BuildingEnabled>().is_none_or(|e| e.0);
        let wagons = world.try_query::<(&WagonYard, &WagonTrip, &WagonLegs)>();
        let (mut count, mut out, mut loaded, mut legs) = (0, 0, 0u64, 0u64);
        for (_, trip, last) in wagons.iter().flat_map(|q| q.iter_manual(world)).filter(|(y, ..)| y.0 == yard) {
            count += 1;
            out += !matches!(trip, WagonTrip::Home) as u32;
            loaded += last.0.iter().map(|l| l.loaded as u64).sum::<u64>();
            legs += last.0.len() as u64;
        }
        WagonsView {
            count,
            capacity,
            usable: if on { (count as f32 * share).floor() as u32 } else { 0 },
            out,
            filled: (legs > 0).then(|| loaded as f32 / (legs * capacity as u64) as f32),
        }
    }
}

/// How many days of its needs a town keeps in reserve, which the player sets.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReserveView {
    pub days: u32,
    /// The most it can be set to; the least is 1.
    pub max_days: u32,
}

/// The room kept for one resource alone in a storage building, which the player sets.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageShareView {
    /// The resource's id and name.
    pub id: String,
    pub name: String,
    /// The percentage of the capacity kept for it; what all of them leave is shared.
    pub percent: u32,
    /// The same as an amount.
    pub room: u32,
    /// How much of it is held, in its own room or not.
    pub held: u32,
}

impl StorageShareView {
    /// Every resource's, in a building that can hold `capacity`.
    fn all(world: &World, shares: &BuildingStorageShares, stockpile: &BuildingStockpile, capacity: u32) -> Vec<Self> {
        let mut resources: Vec<(ResourceOrder, Entity)> =
            world.iter_entities().filter_map(|e| Some((*e.get::<ResourceOrder>()?, e.id()))).collect();
        resources.sort();
        resources
            .into_iter()
            .filter_map(|(_, r)| {
                let resource = ResourceRefView::of(world, r)?;
                Some(StorageShareView {
                    id: resource.id,
                    name: resource.name,
                    percent: shares.percent(r),
                    room: shares.room(r, capacity),
                    held: stockpile.get(r),
                })
            })
            .collect()
    }
}

/// What a building is producing, and what comes in next.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductionView {
    /// Days each of them takes to make a batch, taking turns; `None` if it produces by season.
    pub per_days: Option<u32>,
    /// Days until the next batch or day of harvest comes in, or, if nothing grows, until it sows.
    pub days_left: u32,
    /// How many of them bring it in; 0 for a seasonal building with nothing growing.
    pub ready: u32,
    /// What they will bring in if as much work is done each day from here on as today: the whole crop while it grows,
    /// a day's part of it during the harvest; empty if nothing grows.
    pub expected: Vec<ResourceAmountView>,
    /// During a harvest, how many days of it are still to come.
    pub harvest_days_left: Option<u32>,
    /// For a seasonal building, the next sowing or first day of harvest.
    pub day: Option<u32>,
    pub month_name: Option<String>,
    /// What it makes a day at its pace (`pace_a_day`), not rounded, as batches come in only now and then.
    pub pace: Vec<ResourceRateView>,
}

/// An amount of a resource a day, not rounded.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceRateView {
    pub id: String,
    pub name: String,
    pub amount: f32,
}

/// Some workers of one population class.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkersView {
    /// The population class's id and name.
    pub id: String,
    pub name: String,
    /// How many it needs.
    pub count: u32,
    /// How many work there today.
    pub assigned: u32,
}

impl BuildingKindRefView {
    pub fn of(world: &World, kind: Entity) -> Option<Self> {
        let e = world.get_entity(kind).ok()?;
        Some(BuildingKindRefView {
            id: e.get::<BuildingKindId>()?.0.clone(),
            name: e.get::<BuildingKindName>()?.0.clone(),
            produces: e
                .get::<BuildingKindProduces>()
                .map(|p| p.0.iter().filter_map(|a| ResourceRefView::of(world, a.resource)).collect())
                .unwrap_or_default(),
        })
    }
}

impl ProductionView {
    /// What `count` buildings of `kind` are producing, given their cycle or crop and the `work` done a day.
    fn of(world: &World, kind: EntityRef, count: u32, work: f32, cycle: Option<&BuildingCycle>, crop: Option<&BuildingCrop>) -> Option<Self> {
        let produces = kind.get::<BuildingKindProduces>()?;
        let amounts = |buildings: u32, share: f32| -> Vec<ResourceAmountView> {
            let of = |a: &ResourceAmount| ResourceAmountView::of(world, a.resource, scale(a.amount * buildings, share));
            produces.0.iter().filter(|_| buildings > 0).filter_map(of).collect()
        };

        // All year round: the next day on which any of them finish.
        if let Some(cycle) = cycle {
            let per_days = kind.get::<BuildingKindPerDays>()?.0;
            let days_left = (1..=per_days).find(|&ahead| cycle.due(count, ahead) > 0)?;
            let ready = cycle.due(count, days_left);
            let expected = amounts(ready, cycle.share(days_left, work));
            return Some(ProductionView { per_days: Some(per_days), days_left, ready, expected, harvest_days_left: None, day: None, month_name: None, pace: Vec::new() });
        }

        // By season: the next day of harvest, the start of it, or the next sowing if nothing grows.
        // Work on the harvest days doesn't add to the crop, so the last day that does is the one before.
        let season = kind.get::<BuildingKindSeason>()?;
        let calendar = world.resource::<Calendar>();
        let until = |date| calendar.days_until(world.resource::<GameDate>().year_day(), date);
        let (date, days_left, ready, share, harvest_days_left) = match *crop? {
            BuildingCrop::Resting => (season.sow, until(season.sow), 0, 0.0, None),
            BuildingCrop::Growing { worked } => {
                let days_left = until(season.harvest);
                let share = (worked + (days_left - 1) as f32 * work) / calendar.days_until(season.sow, season.harvest) as f32;
                (season.harvest, days_left, count, share.min(work), None)
            }
            BuildingCrop::Harvesting { grown, days } => {
                (season.harvest, 1, count, grown.min(work) / season.harvest_days as f32, Some(season.harvest_days - days))
            }
        };
        Some(ProductionView {
            per_days: None,
            days_left,
            ready,
            expected: amounts(ready, share),
            harvest_days_left,
            day: Some(date.day),
            month_name: calendar.month(date.month).map(|m| m.name.clone()),
            pace: Vec::new(),
        })
    }
}

impl BuildingView {
    pub fn of(world: &World, building: Entity) -> Option<Self> {
        let b = world.get_entity(building).ok()?;
        let count = b.get::<BuildingCount>()?.0;
        let staff = b.get::<BuildingStaff>().copied().unwrap_or_default();
        let kind_entity = b.get::<BuildingOfKind>()?.0;
        let kind = world.get_entity(kind_entity).ok()?;
        // The work it gets done a day, out of a full day's.
        let work = staff.share() * b.get::<BuildingEfficiency>().map_or(1.0, |e| e.0);
        Some(BuildingView {
            kind: BuildingKindRefView::of(world, kind_entity)?,
            ground_id: kind
                .get::<BuildingKindGround>()
                .and_then(|g| world.get::<GroundId>(g.0))
                .map(|id| id.0.clone()),
            count,
            enabled: b.get::<BuildingEnabled>().is_none_or(|e| e.0),
            acres: kind.get::<BuildingKindAcres>().map(|a| a.0 * count),
            capacity: kind.get::<BuildingKindCapacity>().map(|c| c.0 * count),
            stockpile: kind.get::<BuildingKindCapacity>().zip(b.get::<BuildingStockpile>()).map(|(c, s)| {
                StockpileView::new(world, c.0 * count, &s.0)
            }),
            rot_speed: b.contains::<BuildingRot>().then(|| rot_speed(work)),
            overflow_losses: kind
                .get::<BuildingKindCapacity>()
                .zip(kind.get::<BuildingKindOverflowLoss>())
                .zip(b.get::<BuildingStockpile>())
                .map(|((capacity, loss), stockpile)| {
                    let outside = overflow(stockpile, capacity.0 * count, b.get::<BuildingStorageShares>(), b.get::<BuildingProvisions>());
                    let losses = outside.into_iter().map(|(r, n)| (r, (n * loss.0).round() as u32)).filter(|&(_, n)| n > 0).collect();
                    ResourceAmountView::listed(world, &losses)
                })
                .unwrap_or_default(),
            demands: b.get::<BuildingDemands>().map(|d| ResourceAmountView::listed(world, &d.0)).unwrap_or_default(),
            reserve: b
                .get::<BuildingReserveDays>()
                .map(|d| ReserveView { days: d.0, max_days: world.resource::<Calendar>().year_days() }),
            storage_shares: kind
                .get::<BuildingKindCapacity>()
                .zip(b.get::<BuildingStorageShares>())
                .zip(b.get::<BuildingStockpile>())
                .map(|((capacity, shares), stockpile)| StorageShareView::all(world, shares, stockpile, capacity.0 * count))
                .unwrap_or_default(),
            retails: kind.contains::<BuildingKindMarketplace>(),
            trades: kind.contains::<BuildingKindTradingHall>(),
            wagons: kind.get::<BuildingKindWagons>().map(|w| WagonsView::of(world, b.id(), w.capacity)),
            treasury: b.get::<BuildingTreasury>().map(|t| CoinsView::of(world, &t.0)),
            production: ProductionView::of(world, kind, count, work, b.get::<BuildingCycle>(), b.get::<BuildingCrop>()).map(|p| {
                let year = world.resource::<Calendar>().year_days();
                let pace = pace_a_day(world, building, year).unwrap_or_default().into_iter();
                let pace = pace.filter_map(|(r, amount)| ResourceRefView::of(world, r).map(|r| ResourceRateView { id: r.id, name: r.name, amount }));
                ProductionView { pace: pace.collect(), ..p }
            }),
            supplied: b.get::<BuildingSupplied>().map(|s| s.0),
            workers: kind
                .get::<BuildingKindWorkers>()
                .map(|w| {
                    w.0.iter()
                        .filter_map(|g| {
                            let p = world.get_entity(g.population).ok()?;
                            let working = b.get::<BuildingHouseholds>().into_iter().flat_map(|w| w.iter());
                            let assigned = working.filter(|&h| world.get::<HouseholdClass>(h).is_some_and(|c| c.0 == g.population)).count() as u32;
                            Some(WorkersView {
                                id: p.get::<PopulationId>()?.0.clone(),
                                name: p.get::<PopulationName>()?.0.clone(),
                                count: g.count * count,
                                assigned,
                            })
                        })
                        .collect()
                })
                .unwrap_or_default(),
            staff_assigned: staff.assigned,
            staff_needed: staff.needed,
            description: kind.get::<BuildingKindDescription>().map(|d| d.0.clone()).unwrap_or_default(),
        })
    }

    /// Every building of a settlement, in the order `settlements.ron` lists them.
    pub fn of_settlement(world: &World, settlement: Entity) -> Vec<Self> {
        world
            .get::<SettlementBuildings>(settlement)
            .map(|bs| bs.iter().filter_map(|b| Self::of(world, b)).collect())
            .unwrap_or_default()
    }
}
