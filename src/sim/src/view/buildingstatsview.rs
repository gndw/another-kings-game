use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use serde::Serialize;

use super::{CoinsView, ResourceAmountView, ResourceRefView};
use crate::components::*;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingStatsView {
    pub kind_id: String,
    pub days: u32,
    pub efficiency: Option<f32>,
    pub produced: Vec<ResourceAmountView>,
    pub consumed: Vec<ResourceAmountView>,
    pub rotted: Vec<ResourceAmountView>,
    pub exported: Vec<ResourceAmountView>,
    pub imported: Vec<ResourceAmountView>,
    pub sold: Vec<ResourceAmountView>,
    pub earned: Vec<CoinsView>,
    pub moved: Option<MovedView>,
    pub stock_change: Option<Vec<ResourceChangeView>>,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MovedView {
    pub used: u32,
    pub capacity: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceChangeView {
    pub id: String,
    pub name: String,
    pub change: i64,
}

impl BuildingStatsView {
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

        let total = |of: fn(&BuildingDay) -> &BTreeMap<Entity, u32>| {
            let mut sum: BTreeMap<Entity, u32> = BTreeMap::new();
            for (&r, &n) in recent.clone().flat_map(of) {
                *sum.entry(r).or_default() += n;
            }
            ResourceAmountView::listed(world, &sum)
        };

        let each: Vec<f32> = recent.clone().filter_map(|d| d.efficiency).collect();
        let efficiency = match each.len() {
            0 => b.get::<BuildingEfficiency>().map(|e| e.0),
            n => Some(each.iter().sum::<f32>() / n as f32),
        };

        Some(BuildingStatsView {
            kind_id: kind.get::<BuildingKindId>()?.0.clone(),
            days: covered,
            efficiency,
            produced: total(|d| &d.produced),
            consumed: total(|d| &d.consumed),
            rotted: total(|d| &d.rotted),
            exported: total(|d| &d.exported),
            imported: total(|d| &d.imported),
            sold: total(|d| &d.sold),
            earned: CoinsView::of_sum(world, recent.clone().map(|d| d.earned).sum()),
            moved: b.contains::<BuildingLogistics>().then(|| MovedView {
                used: recent.clone().map(|d| d.moved.used).sum(),
                capacity: recent.clone().map(|d| d.moved.capacity).sum(),
            }),
            stock_change: b.contains::<BuildingStockpile>().then(|| stock_change(world, recent.clone())),
        })
    }
}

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
