use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use serde::Serialize;

use super::ResourceRefView;
use crate::components::*;
use crate::resources::Calendar;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplyView {
    pub id: String,
    pub name: String,
    pub uses: u32,
    pub household_uses: u32,
    pub makes: u32,
    pub potential: u32,
    pub imports: u32,
    pub exports: u32,
}

#[derive(Debug, Clone, Copy, Default)]
struct Traded {
    imports: u32,
    exports: u32,
}

const TRADE_DAYS: usize = 30;

impl SupplyView {
    pub fn of_settlement(world: &World, settlement: Entity) -> Vec<Self> {
        let buildings = || world.get::<SettlementBuildings>(settlement).into_iter().flat_map(|bs| bs.iter());
        let Some(keeper) = buildings().find(|&b| world.get::<BuildingNeeds>(b).is_some()) else { return Vec::new() };

        let year = world.resource::<Calendar>().year_days();
        let mut makes: BTreeMap<Entity, f32> = BTreeMap::new();
        for building in buildings() {
            for (resource, amount) in pace_a_day(world, building, year).unwrap_or_default() {
                *makes.entry(resource).or_default() += amount;
            }
        }

        let mut potential: BTreeMap<Entity, f32> = BTreeMap::new();
        for building in buildings().filter(|&b| world.get::<BuildingEnabled>(b).is_none_or(|e| e.0)) {
            for (resource, amount) in batches_a_day(world, building, year, 1.0).unwrap_or_default() {
                *potential.entry(resource).or_default() += amount;
            }
        }

        let mut traded: BTreeMap<Entity, Traded> = BTreeMap::new();
        if let Some(trades) = world.get::<SettlementTrades>(settlement) {
            let days = trades.last(TRADE_DAYS).count().max(1) as u32;
            let mut totals: BTreeMap<Entity, Traded> = BTreeMap::new();
            for day in trades.last(TRADE_DAYS) {
                for (&(r, flow), amount) in day {
                    let t = totals.entry(r).or_default();
                    match flow {
                        TradeFlow::Sent { .. } => t.exports += amount.goods,
                        TradeFlow::Received { .. } => t.imports += amount.goods,
                    }
                }
            }
            for (r, t) in totals.into_iter().filter(|(_, t)| t.imports > 0 || t.exports > 0) {
                traded.insert(r, Traded { imports: (t.imports as f32 / days as f32).round() as u32, exports: (t.exports as f32 / days as f32).round() as u32 });
            }
        }

        let mut uses = world.get::<BuildingNeeds>(keeper).map(|n| n.total()).unwrap_or_default();
        for &resource in makes.keys().chain(traded.keys()) {
            uses.entry(resource).or_default();
        }
        let mut goods: Vec<(Entity, u32, u32)> = uses
            .into_iter()
            .map(|(r, n)| (r, n, makes.get(&r).map_or(0, |m| m.round() as u32)))
            .filter(|&(r, n, m)| n > 0 || m > 0 || traded.contains_key(&r))
            .collect();
        goods.sort_by_key(|&(r, ..)| world.get::<ResourceOrder>(r).copied());
        goods.into_iter()
            .filter_map(|(resource, uses, makes)| {
                let r = ResourceRefView::of(world, resource)?;
                let t = traded.get(&resource).copied().unwrap_or_default();
                Some(SupplyView {
                    id: r.id,
                    name: r.name,
                    uses,
                    household_uses: world.get::<BuildingNeeds>(keeper).and_then(|n| n.households.get(&resource).copied()).unwrap_or(0),
                    makes,
                    potential: potential.get(&resource).map_or(0, |p| p.round() as u32),
                    imports: t.imports,
                    exports: t.exports,
                })
            })
            .collect()
    }
}

pub(crate) fn pace_a_day(world: &World, building: Entity, year: u32) -> Option<Vec<(Entity, f32)>> {
    let b = world.get_entity(building).ok()?;
    let today = || b.get::<BuildingStaff>().map_or(0.0, |s| s.share()) * b.get::<BuildingEfficiency>().map_or(1.0, |e| e.0);
    let work = b.get::<BuildingCycle>().map_or_else(today, |c| c.pace());
    batches_a_day(world, building, year, work)
}

fn batches_a_day(world: &World, building: Entity, year: u32, work: f32) -> Option<Vec<(Entity, f32)>> {
    let b = world.get_entity(building).ok()?;
    let kind = world.get_entity(b.get::<BuildingOfKind>()?.0).ok()?;
    let days = kind.get::<BuildingKindPerDays>().map_or(year, |d| d.0);
    let batches = b.get::<BuildingCount>()?.0 as f32 * work / days as f32;
    Some(kind.get::<BuildingKindProduces>()?.0.iter().map(|a| (a.resource, a.amount as f32 * batches)).collect())
}
