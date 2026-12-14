//! What a settlement's buildings did over the last days, for the land panel (`get_building_stats`).

use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use serde::Serialize;

use super::{CoinsView, ResourceAmountView, ResourceRefView};
use crate::components::*;

/// What a building (all of its kind in the settlement) did over a stretch of days, up to today.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingStatsView {
    /// The id of its kind; a settlement has one building entry of each.
    pub kind_id: String,
    /// How many days these cover: those asked for, or fewer if its history is shorter.
    pub days: u32,
    /// How well its workers worked, 1 being a full day's work, on average; `None` where it has none.
    pub efficiency: Option<f32>,
    pub produced: Vec<ResourceAmountView>,
    pub consumed: Vec<ResourceAmountView>,
    /// What rotted in it or was lost for lack of room; empty if it stores nothing.
    pub rotted: Vec<ResourceAmountView>,
    /// What it sold, for `earned`: the market to households, the steward's office to other kingdoms,
    /// the port overseas.
    pub sold: Vec<ResourceAmountView>,
    pub earned: Vec<CoinsView>,
    /// What it bought, for `spent`: the steward's office from other kingdoms, the port from them or
    /// from overseas.
    pub bought: Vec<ResourceAmountView>,
    pub spent: Vec<CoinsView>,
    /// The goods it handled, out of how many it could: sold by the market, or shipped by a port; for the
    /// carters' yard and the steward's office, the carts on the road, added up over the days. `None` elsewhere.
    pub moved: Option<MovedView>,
    /// How much more (or less) of each resource it holds than at the start; `None` if it stores nothing.
    pub stock_change: Option<Vec<ResourceChangeView>>,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MovedView {
    pub used: u32,
    pub capacity: u32,
}

/// How much more of a resource there is than before; below 0 if less.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceChangeView {
    /// The resource's id and name.
    pub id: String,
    pub name: String,
    pub change: i64,
}

impl BuildingStatsView {
    /// Every building of the settlement `settlement_id`, over the last `days` days (at most a year).
    pub fn of_settlement(world: &mut World, settlement_id: &str, days: u32) -> Vec<Self> {
        let mut settlements = world.query::<(&SettlementId, &SettlementBuildings)>();
        let buildings: Vec<Entity> = settlements
            .iter(world)
            .find(|(id, _)| id.0 == settlement_id)
            .map(|(_, buildings)| buildings.iter().collect())
            .unwrap_or_default();
        buildings.into_iter().filter_map(|b| Self::of(world, b, days as usize)).collect()
    }

    fn of(world: &World, building: Entity, days: usize) -> Option<Self> {
        let b = world.get_entity(building).ok()?;
        let kind = world.get_entity(b.get::<BuildingOfKind>()?.0).ok()?;
        let recent = b.get::<BuildingHistory>()?.last(days);
        let covered = recent.clone().count() as u32;

        // Totals of each resource over the days.
        let total = |of: fn(&BuildingDay) -> &BTreeMap<Entity, u32>| {
            let mut sum: BTreeMap<Entity, u32> = BTreeMap::new();
            for (&r, &n) in recent.clone().flat_map(of) {
                *sum.entry(r).or_default() += n;
            }
            ResourceAmountView::listed(world, &sum)
        };

        // Without any history, how efficient it is now is all there is to show.
        let each: Vec<f32> = recent.clone().filter_map(|d| d.efficiency).collect();
        let efficiency = match each.len() {
            0 => b.get::<BuildingEfficiency>().map(|e| e.0),
            n => Some(each.iter().sum::<f32>() / n as f32),
        };

        let moves = b.contains::<BuildingLogistics>() || kind.contains::<BuildingKindPort>();
        Some(BuildingStatsView {
            kind_id: kind.get::<BuildingKindId>()?.0.clone(),
            days: covered,
            efficiency,
            produced: total(|d| &d.produced),
            consumed: total(|d| &d.consumed),
            rotted: total(|d| &d.rotted),
            sold: total(|d| &d.sold),
            earned: CoinsView::of_sum(world, recent.clone().map(|d| d.earned).sum()),
            bought: total(|d| &d.bought),
            spent: CoinsView::of_sum(world, recent.clone().map(|d| d.spent).sum()),
            moved: moves.then(|| MovedView {
                used: recent.clone().map(|d| d.moved.used).sum(),
                capacity: recent.clone().map(|d| d.moved.capacity).sum(),
            }),
            stock_change: b.contains::<BuildingStockpile>().then(|| stock_change(world, recent.clone())),
        })
    }
}

/// How a storage building's stock changed over some days, in `resources.ron` order; only what did.
fn stock_change<'a>(world: &World, days: impl Iterator<Item = &'a BuildingDay>) -> Vec<ResourceChangeView> {
    let mut sum: BTreeMap<Entity, i64> = BTreeMap::new();
    for (&r, &n) in days.flat_map(|d| &d.stock_change) {
        *sum.entry(r).or_default() += n;
    }
    let mut list: Vec<(Entity, i64)> = sum.into_iter().filter(|&(_, n)| n != 0).collect();
    list.sort_by_key(|&(r, _)| world.get::<ResourceOrder>(r).copied());
    list.into_iter()
        .filter_map(|(r, change)| {
            let resource = ResourceRefView::of(world, r)?;
            Some(ResourceChangeView { id: resource.id, name: resource.name, change })
        })
        .collect()
}
