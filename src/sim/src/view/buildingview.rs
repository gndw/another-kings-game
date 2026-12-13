//! Buildings as the UI sees them: a settlement's buildings (`BuildingView`, in the settlement
//! views), and short references to kinds of building (`BuildingKindRefView`, in the ground views).

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use crate::resources::{Calendar, GameDate};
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
    /// Acres of its ground it takes; `None` if it needs no ground.
    pub acres: Option<u32>,
    /// How much it stores; `None` if it stores nothing.
    pub capacity: Option<u32>,
    /// What it holds now, out of `capacity`; `None` if it stores nothing.
    pub stockpile: Option<StockpileView>,
    /// Whether it is the town administration, which runs the settlement's logistics.
    pub administers: bool,
    /// For the town administration: what its town wants from the rest of the kingdom (how far
    /// its storehouses are below its reserve). Empty otherwise.
    pub demands: Vec<ResourceAmountView>,
    /// For the town administration and the steward's office: the goods they can move today; `None`
    /// elsewhere.
    pub logistics: Option<LogisticsView>,
    /// Whether it is the market, where the town's households buy what they need.
    pub retails: bool,
    /// Whether it is the steward's office, which runs the kingdom's trade.
    pub stewards: bool,
    /// The coins the kingdom holds, in the steward's office; `None` elsewhere.
    pub treasury: Option<Vec<CoinsView>>,
    /// How many goods it can ship overseas a day with the work it gets done; `None` if it is no port.
    pub cargo_per_day: Option<u32>,
    /// What the kingdom offers and wants today; only on the steward's office and ports.
    pub market: Option<MarketView>,
    /// What it holds of its own, resource by resource, what it produces first;
    /// empty if it has no internal storage.
    pub internal_storage: Vec<InternalStorageView>,
    /// What it is producing; `None` if it produces nothing.
    pub production: Option<ProductionView>,
    /// Who works it: how many of each class it needs.
    pub workers: Vec<WorkersView>,
    /// How many workers it got today, out of how many it needs.
    pub staff_assigned: u32,
    pub staff_needed: u32,
    /// How well its workers work, 1 being a full day's work, on average, less if it is short of what it
    /// consumes; `None` where it makes no difference (storehouses, markets).
    pub efficiency: Option<f32>,
    /// What it consumes each day (its workers live on their wages).
    pub consumes: Vec<ResourceAmountView>,
}

/// How many goods a building can move today, and how many it has.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogisticsView {
    pub used: u32,
    pub capacity: u32,
}

/// What a building is producing, and what comes in next.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductionView {
    /// Days each of them takes to make a batch, taking turns; `None` if it produces by season.
    pub per_days: Option<u32>,
    /// What all of them make in those days, or in a season, with all the work done.
    pub full: Vec<ResourceAmountView>,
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
}

/// What a kingdom offers to sell and wants to buy, in `resources.ron` order.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketView {
    pub supply: Vec<ResourceAmountView>,
    pub demand: Vec<ResourceAmountView>,
    /// How much of anything it also buys from other kingdoms to resell overseas.
    pub resale: u32,
}

/// What a building holds of one resource in its internal storage, out of its room for it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InternalStorageView {
    /// The resource's id and name.
    pub id: String,
    pub name: String,
    pub amount: u32,
    pub capacity: u32,
}

/// Some workers of one population class.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkersView {
    /// The population class's id and name.
    pub id: String,
    pub name: String,
    pub count: u32,
    /// What each is paid a day.
    pub wage: Vec<CoinsView>,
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
        let full = amounts(count, 1.0);

        // All year round: the next day on which any of them finish.
        if let Some(cycle) = cycle {
            let per_days = kind.get::<BuildingKindPerDays>()?.0;
            let days_left = (1..=per_days).find(|&ahead| cycle.due(count, ahead) > 0)?;
            let ready = cycle.due(count, days_left);
            let expected = amounts(ready, cycle.share(days_left, work));
            return Some(ProductionView { per_days: Some(per_days), full, days_left, ready, expected, harvest_days_left: None, day: None, month_name: None });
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
            full,
            days_left,
            ready,
            expected: amounts(ready, share),
            harvest_days_left,
            day: Some(date.day),
            month_name: calendar.month(date.month).map(|m| m.name.clone()),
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
            acres: kind.get::<BuildingKindAcres>().map(|a| a.0 * count),
            capacity: kind.get::<BuildingKindCapacity>().map(|c| c.0 * count),
            stockpile: kind.get::<BuildingKindCapacity>().zip(b.get::<BuildingStockpile>()).map(|(c, s)| {
                StockpileView::new(world, c.0 * count, &s.0)
            }),
            administers: kind.contains::<BuildingKindAdministration>(),
            demands: b.get::<BuildingDemands>().map(|d| ResourceAmountView::listed(world, &d.0)).unwrap_or_default(),
            logistics: b.get::<BuildingLogistics>().map(|l| LogisticsView { used: l.used, capacity: l.capacity }),
            retails: kind.contains::<BuildingKindMarketplace>(),
            stewards: kind.contains::<BuildingKindStewardship>(),
            treasury: b.get::<BuildingTreasury>().map(|t| CoinsView::of(world, &t.0)),
            cargo_per_day: kind.get::<BuildingKindPort>().map(|p| p.cargo(count, work)),
            market: b.get::<BuildingMarket>().map(|m| MarketView {
                supply: ResourceAmountView::listed(world, &m.supply),
                demand: ResourceAmountView::listed(world, &m.demand),
                resale: m.resale,
            }),
            internal_storage: kind
                .get::<BuildingKindInternalStorage>()
                .map(|kind_storage| {
                    let held = b.get::<BuildingInternalStorage>();
                    kind_storage
                        .0
                        .iter()
                        .filter_map(|a| {
                            let r = ResourceRefView::of(world, a.resource)?;
                            Some(InternalStorageView {
                                id: r.id,
                                name: r.name,
                                amount: held.map_or(0, |h| h.get(a.resource)),
                                capacity: kind_storage.capacity(a.resource, count),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default(),
            production: ProductionView::of(world, kind, count, work, b.get::<BuildingCycle>(), b.get::<BuildingCrop>()),
            workers: kind
                .get::<BuildingKindWorkers>()
                .map(|w| {
                    w.0.iter()
                        .filter_map(|g| {
                            let p = world.get_entity(g.population).ok()?;
                            Some(WorkersView {
                                id: p.get::<PopulationId>()?.0.clone(),
                                name: p.get::<PopulationName>()?.0.clone(),
                                count: g.count * count,
                                wage: CoinsView::of_sum(world, g.wage),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default(),
            staff_assigned: staff.assigned,
            staff_needed: staff.needed,
            efficiency: b.get::<BuildingEfficiency>().map(|e| e.0),
            consumes: daily_needs(kind.get::<BuildingKindConsumes>(), count)
                .into_iter()
                .filter_map(|(r, n)| ResourceAmountView::of(world, r, n))
                .collect(),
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
