//! Whether a town makes what it uses, good by good.

use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use serde::Serialize;

use super::ResourceRefView;
use crate::components::*;
use crate::resources::Calendar;

/// How much of one resource a town uses and makes, everything a day.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplyView {
    /// The resource's id and name.
    pub id: String,
    pub name: String,
    /// What its households can buy with their wages and what its buildings consume; 0 if it only makes it.
    pub uses: u32,
    /// How much of that its households buy.
    pub household_uses: u32,
    /// What its buildings make at their pace (`pace_a_day`), a harvest spread over the whole year.
    pub makes: u32,
    /// What its buildings that are turned on would make with all their workers at full health (work 1), to set
    /// `makes` against.
    pub potential: u32,
    /// What other towns are agreed to send it a day, and what came in a day of late (`AgreementDeliveries`).
    pub imports: u32,
    pub imported: f32,
    /// What it is agreed to send other towns a day, and what reached them a day of late.
    pub exports: u32,
    pub exported: f32,
}

/// What a town trades of one good a day: agreed and come in, each way.
#[derive(Debug, Clone, Copy, Default)]
struct Traded {
    imports: u32,
    imported: f32,
    exports: u32,
    exported: f32,
}

impl SupplyView {
    /// Every resource the settlement uses or makes, in `resources.ron` order.
    pub fn of_settlement(world: &World, settlement: Entity) -> Vec<Self> {
        let buildings = || world.get::<SettlementBuildings>(settlement).into_iter().flat_map(|bs| bs.iter());
        let Some(keeper) = buildings().find(|&b| world.get::<BuildingNeeds>(b).is_some()) else { return Vec::new() };

        // What each building makes a day.
        let year = world.resource::<Calendar>().year_days();
        let mut makes: BTreeMap<Entity, f32> = BTreeMap::new();
        for building in buildings() {
            for (resource, amount) in pace_a_day(world, building, year).unwrap_or_default() {
                *makes.entry(resource).or_default() += amount;
            }
        }

        // What they would make with every worker there, at full health.
        let mut potential: BTreeMap<Entity, f32> = BTreeMap::new();
        for building in buildings().filter(|&b| world.get::<BuildingEnabled>(b).is_none_or(|e| e.0)) {
            for (resource, amount) in batches_a_day(world, building, year, 1.0).unwrap_or_default() {
                *potential.entry(resource).or_default() += amount;
            }
        }

        // What its agreements bring in and send out.
        let mut traded: BTreeMap<Entity, Traded> = BTreeMap::new();
        // Exports go to the port to be sold, not into its town; one-time shipments aren't a day's supply.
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

        // What it uses of each, also of what it only makes or trades.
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

/// What a building makes a day at its pace: its batches, at the work done a day over its last cycle, or its
/// one harvest a year at today's work, spread evenly over the days. `None` if it makes nothing.
pub(crate) fn pace_a_day(world: &World, building: Entity, year: u32) -> Option<Vec<(Entity, f32)>> {
    let b = world.get_entity(building).ok()?;
    let today = || b.get::<BuildingStaff>().map_or(0.0, |s| s.share()) * b.get::<BuildingEfficiency>().map_or(1.0, |e| e.0);
    let work = b.get::<BuildingCycle>().map_or_else(today, |c| c.pace());
    batches_a_day(world, building, year, work)
}

/// What a building makes a day if `work` is done each day (1: all its workers there, at full health). `None` if it
/// makes nothing.
fn batches_a_day(world: &World, building: Entity, year: u32, work: f32) -> Option<Vec<(Entity, f32)>> {
    let b = world.get_entity(building).ok()?;
    let kind = world.get_entity(b.get::<BuildingOfKind>()?.0).ok()?;
    let days = kind.get::<BuildingKindPerDays>().map_or(year, |d| d.0);
    let batches = b.get::<BuildingCount>()?.0 as f32 * work / days as f32;
    Some(kind.get::<BuildingKindProduces>()?.0.iter().map(|a| (a.resource, a.amount as f32 * batches)).collect())
}
