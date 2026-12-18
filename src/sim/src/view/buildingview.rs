use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use crate::resources::{Calendar, GameDate};
use crate::systems::{kept_rooms, overflow, rot_speed};
use super::supplyview::pace_a_day;
use super::{CoinsView, ResourceAmountView, ResourceRefView, StockpileView};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingKindRefView {
    pub id: String,
    pub name: String,
    pub produces: Vec<ResourceRefView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingView {
    pub kind: BuildingKindRefView,
    pub building_type: Option<BuildingType>,
    pub managed_by: Option<String>,
    pub ground_id: Option<String>,
    pub count: u32,
    pub enabled: bool,
    pub acres: Option<u32>,
    pub capacity: Option<u32>,
    pub stockpile: Option<StockpileView>,
    pub rot_speed: Option<f32>,
    pub overflow_losses: Vec<ResourceAmountView>,
    pub demands: Vec<ResourceAmountView>,
    pub retails: bool,
    pub trades: bool,
    pub wagons: Option<WagonsView>,
    pub port: Option<PortView>,
    pub treasury: Option<Vec<CoinsView>>,
    pub production: Option<ProductionView>,
    pub supplied: Option<f32>,
    pub workers: Vec<WorkersView>,
    pub staff_assigned: u32,
    pub staff_needed: u32,
    pub description: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortView {
    pub buys_at: f32,
    pub sells_at: f32,
    pub ships_a_day: u32,
    pub full_ships_a_day: u32,
    pub hold: Vec<ResourceAmountView>,
    pub hold_limit: u32,
    pub landed: Vec<ResourceAmountView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WagonsView {
    pub count: u32,
    pub capacity: u32,
    pub usable: u32,
    pub out: u32,
    pub filled: Option<f32>,
}

impl WagonsView {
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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductionView {
    pub per_days: Option<u32>,
    pub days_left: u32,
    pub ready: u32,
    pub expected: Vec<ResourceAmountView>,
    pub harvest_days_left: Option<u32>,
    pub day: Option<u32>,
    pub month_name: Option<String>,
    pub pace: Vec<ResourceRateView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceRateView {
    pub id: String,
    pub name: String,
    pub amount: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkersView {
    pub id: String,
    pub name: String,
    pub count: u32,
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
    fn of(world: &World, kind: EntityRef, count: u32, work: f32, cycle: Option<&BuildingCycle>, crop: Option<&BuildingCrop>) -> Option<Self> {
        let produces = kind.get::<BuildingKindProduces>()?;
        let amounts = |buildings: u32, share: f32| -> Vec<ResourceAmountView> {
            let of = |a: &ResourceAmount| ResourceAmountView::of(world, a.resource, scale(a.amount * buildings, share));
            produces.0.iter().filter(|_| buildings > 0).filter_map(of).collect()
        };

        if let Some(cycle) = cycle {
            let per_days = kind.get::<BuildingKindPerDays>()?.0;
            let days_left = (1..=per_days).find(|&ahead| cycle.due(count, ahead) > 0)?;
            let ready = cycle.due(count, days_left);
            let expected = amounts(ready, cycle.share(days_left, work));
            return Some(ProductionView { per_days: Some(per_days), days_left, ready, expected, harvest_days_left: None, day: None, month_name: None, pace: Vec::new() });
        }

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
        let work = staff.share() * b.get::<BuildingEfficiency>().map_or(1.0, |e| e.0);
        Some(BuildingView {
            kind: BuildingKindRefView::of(world, kind_entity)?,
            building_type: kind.get::<BuildingKindType>().map(|t| t.0),
            managed_by: b
                .get::<BuildingManagedBy>()
                .and_then(|m| world.get::<BuildingOfKind>(m.0))
                .and_then(|k| world.get::<BuildingKindId>(k.0))
                .map(|id| id.0.clone()),
            ground_id: kind
                .get::<BuildingKindGround>()
                .and_then(|g| world.get::<GroundId>(g.0))
                .map(|id| id.0.clone()),
            count,
            enabled: b.get::<BuildingEnabled>().is_none_or(|e| e.0),
            acres: kind.get::<BuildingKindAcres>().map(|a| a.0 * count),
            capacity: kind.get::<BuildingKindCapacity>().map(|c| c.0 * count),
            stockpile: kind.get::<BuildingKindCapacity>().zip(b.get::<BuildingStockpile>()).map(|(c, s)| {
                StockpileView::new(world, c.0 * count, &s.0, &kept_rooms(c.0 * count, b.get::<BuildingReserves>()))
            }),
            rot_speed: b.contains::<BuildingRot>().then(|| rot_speed(work)),
            overflow_losses: kind
                .get::<BuildingKindCapacity>()
                .zip(kind.get::<BuildingKindOverflowLoss>())
                .zip(b.get::<BuildingStockpile>())
                .map(|((capacity, loss), stockpile)| {
                    let outside = overflow(stockpile, capacity.0 * count, b.get::<BuildingReserves>(), b.get::<BuildingProvisions>());
                    let losses = outside.into_iter().map(|(r, n)| (r, (n * loss.0).round() as u32)).filter(|&(_, n)| n > 0).collect();
                    ResourceAmountView::listed(world, &losses)
                })
                .unwrap_or_default(),
            demands: b.get::<BuildingDemands>().map(|d| ResourceAmountView::listed(world, &d.0)).unwrap_or_default(),
            retails: kind.contains::<BuildingKindMarketplace>(),
            trades: kind.contains::<BuildingKindTradingHall>(),
            wagons: kind.get::<BuildingKindWagons>().map(|w| WagonsView::of(world, b.id(), w.capacity)),
            port: kind.get::<BuildingKindPort>().zip(b.get::<BuildingPortHold>()).map(|(port, hold)| {
                let ships = b.get::<BuildingLogistics>().map_or(0, |l| l.capacity);
                let mut goods: BTreeMap<Entity, u32> = BTreeMap::new();
                for (&(_, r), &n) in &hold.0 {
                    *goods.entry(r).or_default() += n;
                }
                let mut waiting: BTreeMap<Entity, u32> = BTreeMap::new();
                for (&(_, r), &n) in b.get::<BuildingPortLanded>().into_iter().flat_map(|l| l.0.iter()) {
                    *waiting.entry(r).or_default() += n;
                }
                PortView {
                    buys_at: port.buys_at,
                    sells_at: port.sells_at,
                    landed: ResourceAmountView::listed(world, &waiting),
                    ships_a_day: ships,
                    full_ships_a_day: kind.get::<BuildingKindLogistics>().map_or(0, |l| l.0 * count),
                    hold: ResourceAmountView::listed(world, &goods),
                    hold_limit: ships * BuildingPortHold::DAYS,
                }
            }),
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

    pub fn of_settlement(world: &World, settlement: Entity) -> Vec<Self> {
        world
            .get::<SettlementBuildings>(settlement)
            .map(|bs| bs.iter().filter_map(|b| Self::of(world, b)).collect())
            .unwrap_or_default()
    }
}
