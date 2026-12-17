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
    pub imported: f32,
    pub exports: u32,
    pub exported: f32,
}

#[derive(Debug, Clone, Copy, Default)]
struct Traded {
    imports: u32,
    imported: f32,
    exports: u32,
    exported: f32,
}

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
        let agreements = world.try_query::<(&AgreementFrom, &AgreementTo, &AgreementGood, &AgreementRate, &AgreementDeliveries, Has<AgreementExport>, Has<AgreementOnce>)>();
        for (from, to, good, rate, deliveries, export, once) in agreements.iter().flat_map(|q| q.iter_manual(world)) {
            if once || (from.0 != settlement && (export || to.0 != settlement)) {
                continue;
            }
            let t = traded.entry(good.0).or_default();
            if to.0 == settlement && !export {
                t.imports += rate.0;
                t.imported += deliveries.a_day();
            }
            if from.0 == settlement {
                t.exports += rate.0;
                t.exported += deliveries.a_day();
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
                    imported: t.imported,
                    exports: t.exports,
                    exported: t.exported,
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
