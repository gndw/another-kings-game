//! Buildings as the UI sees them: a settlement's buildings (`BuildingView`, in the settlement
//! views), and short references to kinds of building (`BuildingKindRefView`, in the ground views).

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use crate::resources::{Calendar, GameDate};
use crate::systems::rot_speed;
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
    /// How many times as fast goods rot in it as they would with all its workers at efficiency 1; `None` if it
    /// stores nothing.
    pub rot_speed: Option<f32>,
    /// What it carted today; `None` without carts.
    pub carts: Option<CartsView>,
    /// For the storage building that keeps its town's reserves: what the town wants from the rest of the
    /// kingdom (how far its storehouses, with what is on its way, are below them). Empty otherwise.
    pub demands: Vec<ResourceAmountView>,
    /// Whether it is the market, where the town's households buy what they need.
    pub retails: bool,
    /// Whether it is the steward's office, which runs the kingdom's trade.
    pub stewards: bool,
    /// The carts it has on the road; `None` unless it is the steward's office.
    pub directs: Option<DirectsView>,
    /// The coins the kingdom holds, in the steward's office; `None` elsewhere.
    pub treasury: Option<Vec<CoinsView>>,
    /// What the kingdom offers and wants today; only on the steward's office and ports.
    pub market: Option<MarketView>,
    /// What it holds of its own, resource by resource, what it produces first; for a market, what is on its
    /// shelves. Empty if it has no internal storage.
    pub internal_storage: Vec<InternalStorageView>,
    /// What it is producing; `None` if it produces nothing.
    pub production: Option<ProductionView>,
    /// How much of what it consumes it had today, from 0 to 1; `None` if it consumes nothing.
    pub supplied: Option<f32>,
    /// Who works it: how many of each class it needs.
    pub workers: Vec<WorkersView>,
    /// How many workers it got today, out of how many it needs.
    pub staff_assigned: u32,
    pub staff_needed: u32,
    /// What it is for.
    pub description: String,
    /// What building more of it takes and brings; `None` if the player can't.
    pub construction: Option<ConstructionView>,
    /// The ones being built, the first ordered first.
    pub sites: Vec<SiteView>,
}

/// What it takes to build one more of a building, and what that one adds.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConstructionView {
    /// How many days it takes with all its builders doing a full day's work.
    pub days: u32,
    pub builders: u32,
    /// What all its builders are paid for all those days.
    pub wages: Vec<CoinsView>,
    pub materials: Vec<ResourceAmountView>,
    /// How many the player can order at a time.
    pub most_at_once: u32,
    /// What one adds, with all its workers doing a full day's work.
    pub adds: AddsView,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddsView {
    /// For a market: the goods it can sell a day, and how many its shelves hold; `None` elsewhere.
    pub sales: Option<u32>,
    pub shelves: Option<u32>,
    /// The workers it needs once built, and what they are paid a day, all together.
    pub jobs: u32,
    pub wages: Vec<CoinsView>,
}

/// One more building being built.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteView {
    /// The materials it still waits for; empty once building can start.
    pub lacks: Vec<ResourceAmountView>,
    pub builders: u32,
    pub builders_needed: u32,
    /// The share of the work done, from 0 to 1.
    pub done: f32,
    /// How many more days it takes at today's pace; `None` if nobody worked on it today.
    pub days_left: Option<u32>,
}

impl ConstructionView {
    fn of(world: &World, kind: EntityRef) -> Option<Self> {
        kind.get::<BuildingKindBuildable>()?;
        let c = kind.get::<BuildingKindConstruction>()?;
        let a_day = |groups: &[WorkerGroup]| groups.iter().map(|g| g.wage * g.count as u64).sum::<u64>();
        let market = kind.get::<BuildingKindMarketplace>();
        let workers = kind.get::<BuildingKindWorkers>().map_or(&[][..], |w| &w.0);
        Some(ConstructionView {
            days: c.days,
            builders: c.builders(),
            wages: CoinsView::of_sum(world, a_day(&c.workers) * c.days as u64),
            materials: c.materials.iter().filter_map(|a| ResourceAmountView::of(world, a.resource, a.amount)).collect(),
            most_at_once: MOST_AT_ONCE,
            adds: AddsView {
                sales: market.and_then(|_| kind.get::<BuildingKindLogistics>()).map(|l| l.0),
                shelves: market.map(|m| m.shelves),
                jobs: workers.iter().map(|g| g.count).sum(),
                wages: CoinsView::of_sum(world, a_day(workers)),
            },
        })
    }
}

impl SiteView {
    fn of(world: &World, site: Entity, construction: &BuildingKindConstruction) -> Option<Self> {
        let s = world.get_entity(site).ok()?;
        let work = s.get::<ConstructionWork>()?;
        Some(SiteView {
            lacks: ResourceAmountView::listed(world, &s.get::<ConstructionLacks>()?.0),
            builders: s.get::<BuildingHouseholds>().map_or(0, |b| b.iter().count() as u32),
            builders_needed: construction.builders(),
            done: work.done / construction.days as f32,
            days_left: (work.today > 0.0).then(|| (work.left(construction.days) / work.today).ceil() as u32),
        })
    }
}

/// How many carts a steward's office has on the road, out of how many it can direct.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectsView {
    pub used: u32,
    pub capacity: u32,
}

/// What a carters' yard did today, in goods.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CartsView {
    /// How many carts it has a driver for, extra workers too.
    pub count: u32,
    /// How many of them extra workers drive, out of how many it has work for.
    pub extra_filled: u32,
    pub extra_open: u32,
    /// How many of them are on the road to other towns and back.
    pub away: u32,
    /// How many goods one that is home moves a day, and all of them together.
    pub per_cart: u32,
    pub capacity: u32,
    /// What they brought to the market, brought to buildings that consume it, and collected from the
    /// buildings that made it.
    pub market: u32,
    pub supplies: u32,
    pub collecting: u32,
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

impl MarketView {
    pub fn of(world: &World, market: &BuildingMarket) -> Self {
        MarketView {
            supply: ResourceAmountView::listed(world, &market.supply),
            demand: ResourceAmountView::listed(world, &market.demand),
            resale: market.resale,
        }
    }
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
            return Some(ProductionView { per_days: Some(per_days), days_left, ready, expected, harvest_days_left: None, day: None, month_name: None });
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
        })
    }
}

impl BuildingView {
    pub fn of(world: &World, building: Entity) -> Option<Self> {
        let b = world.get_entity(building).ok()?;
        let count = b.get::<BuildingCount>()?.0;
        let staff = b.get::<BuildingStaff>().copied().unwrap_or_default();
        let extra = b.get::<BuildingExtraJobs>().copied().unwrap_or_default();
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
            rot_speed: b.contains::<BuildingRot>().then(|| rot_speed(work)),
            carts: b.get::<BuildingErrands>().zip(b.get::<BuildingLogistics>()).map(|(errands, logistics)| CartsView {
                count: staff.assigned + extra.filled,
                extra_filled: extra.filled,
                extra_open: extra.open,
                away: b.get::<BuildingCartsAway>().map_or(0, |a| a.total),
                per_cart: kind.get::<BuildingKindCarts>().map_or(0, |c| scale(c.load * c.trips_per_day, b.get::<BuildingEfficiency>().map_or(1.0, |e| e.0))),
                capacity: logistics.capacity,
                market: errands.market,
                supplies: errands.supplies,
                collecting: errands.collecting,
            }),
            demands: b.get::<BuildingDemands>().map(|d| ResourceAmountView::listed(world, &d.0)).unwrap_or_default(),
            retails: kind.contains::<BuildingKindMarketplace>(),
            stewards: kind.contains::<BuildingKindStewardship>(),
            directs: b
                .get::<BuildingLogistics>()
                .filter(|_| kind.contains::<BuildingKindStewardship>())
                .map(|l| DirectsView { used: l.used, capacity: l.capacity }),
            treasury: b.get::<BuildingTreasury>().map(|t| CoinsView::of(world, &t.0)),
            market: b.get::<BuildingMarket>().map(|m| MarketView::of(world, m)),
            internal_storage: {
                // Its room for each resource: its kind's, or for a market its shelves, split the way the town
                // uses what it sells.
                let of_kind = kind.get::<BuildingKindInternalStorage>().into_iter().flat_map(|s| &s.0).map(|a| (a.resource, a.amount * count));
                let shelves = kind.get::<BuildingKindMarketplace>().and_then(|m| {
                    let buildings = world.get::<SettlementBuildings>(b.get::<BuildingSettlement>()?.0)?;
                    let needs = buildings.iter().find_map(|b| world.get::<BuildingNeeds>(b))?;
                    Some(m.shelves_for(count, &needs.households))
                });
                let mut shelves = shelves.unwrap_or_default();
                shelves.sort_by_key(|&(r, _)| world.get::<ResourceOrder>(r).copied());
                let held = b.get::<BuildingInternalStorage>();
                of_kind
                    .chain(shelves)
                    .filter_map(|(resource, capacity)| {
                        let r = ResourceRefView::of(world, resource)?;
                        Some(InternalStorageView { id: r.id, name: r.name, amount: held.map_or(0, |h| h.get(resource)), capacity })
                    })
                    .collect()
            },
            production: ProductionView::of(world, kind, count, work, b.get::<BuildingCycle>(), b.get::<BuildingCrop>()),
            supplied: b.get::<BuildingSupplied>().map(|s| s.0),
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
                            })
                        })
                        .collect()
                })
                .unwrap_or_default(),
            staff_assigned: staff.assigned,
            staff_needed: staff.needed,
            description: kind.get::<BuildingKindDescription>().map(|d| d.0.clone()).unwrap_or_default(),
            construction: ConstructionView::of(world, kind),
            sites: b
                .get::<BuildingConstructions>()
                .zip(kind.get::<BuildingKindConstruction>())
                .map(|(sites, c)| sites.iter().filter_map(|s| SiteView::of(world, s, c)).collect())
                .unwrap_or_default(),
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
