//! Whether a town gets what it uses: what its own buildings make and what is brought in, good by good.

use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use serde::Serialize;

use super::ResourceRefView;
use crate::components::*;
use crate::resources::Calendar;

/// How a town is supplied with one resource it uses, everything a day.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplyView {
    /// The resource's id and name.
    pub id: String,
    pub name: String,
    /// What its households can buy with their wages and what its buildings consume.
    pub uses: u32,
    /// How much of that its households buy.
    pub household_uses: u32,
    /// What its buildings make with the workers and efficiency they have today, a harvest spread over the
    /// whole year.
    pub makes: u32,
    /// What came in from other towns of its kingdom, from other kingdoms and from overseas, and what it
    /// sent away, on average over the last year (or as many days as there are): goods come in bursts, so
    /// a few days say little.
    pub from_kingdom: u32,
    pub from_abroad: u32,
    pub from_overseas: u32,
    pub sent: u32,
    /// Whether those averages cover a whole year; until then they may miss what comes only before the
    /// harvest.
    pub is_full_year: bool,
}

impl SupplyView {
    /// Every resource the settlement uses, in `resources.ron` order.
    pub fn of_settlement(world: &World, settlement: Entity) -> Vec<Self> {
        let buildings = || world.get::<SettlementBuildings>(settlement).into_iter().flat_map(|bs| bs.iter());
        let Some(keeper) = buildings().find(|&b| world.get::<BuildingNeeds>(b).is_some()) else { return Vec::new() };

        // What each building makes a day.
        let year = world.resource::<Calendar>().year_days();
        let mut makes: BTreeMap<Entity, f32> = BTreeMap::new();
        for building in buildings() {
            for (resource, amount) in made_a_day(world, building, year).unwrap_or_default() {
                *makes.entry(resource).or_default() += amount;
            }
        }

        // What came in and went out over the year, as its storehouse recorded it.
        let days: Vec<&BuildingDeliveries> =
            world.get::<BuildingHistory>(keeper).into_iter().flat_map(|h| &h.days).map(|d| &d.deliveries).collect();
        let a_day = |resource: Entity, of: fn(&BuildingDeliveries) -> &BTreeMap<Entity, u32>| {
            let total: u64 = days.iter().filter_map(|d| of(d).get(&resource)).map(|&n| n as u64).sum();
            (total as f64 / days.len().max(1) as f64).round() as u32
        };

        let mut used: Vec<(Entity, u32)> =
            world.get::<BuildingNeeds>(keeper).map(|n| n.total()).unwrap_or_default().into_iter().filter(|&(_, n)| n > 0).collect();
        used.sort_by_key(|&(r, _)| world.get::<ResourceOrder>(r).copied());
        used.into_iter()
            .filter_map(|(resource, uses)| {
                let r = ResourceRefView::of(world, resource)?;
                Some(SupplyView {
                    id: r.id,
                    name: r.name,
                    uses,
                    household_uses: world.get::<BuildingNeeds>(keeper).and_then(|n| n.households.get(&resource).copied()).unwrap_or(0),
                    makes: makes.get(&resource).map_or(0, |n| n.round() as u32),
                    from_kingdom: a_day(resource, |d| &d.kingdom),
                    from_abroad: a_day(resource, |d| &d.abroad),
                    from_overseas: a_day(resource, |d| &d.overseas),
                    sent: a_day(resource, |d| &d.sent),
                    is_full_year: days.len() >= year as usize,
                })
            })
            .collect()
    }
}

/// What a building makes a day if it keeps working as well as today: its batches, or its one harvest a year,
/// spread evenly over the days. `None` if it makes nothing.
fn made_a_day(world: &World, building: Entity, year: u32) -> Option<Vec<(Entity, f32)>> {
    let b = world.get_entity(building).ok()?;
    let kind = world.get_entity(b.get::<BuildingOfKind>()?.0).ok()?;
    let work = b.get::<BuildingStaff>()?.share() * b.get::<BuildingEfficiency>().map_or(1.0, |e| e.0);
    let days = kind.get::<BuildingKindPerDays>().map_or(year, |d| d.0);
    let batches = b.get::<BuildingCount>()?.0 as f32 * work / days as f32;
    Some(kind.get::<BuildingKindProduces>()?.0.iter().map(|a| (a.resource, a.amount as f32 * batches)).collect())
}
