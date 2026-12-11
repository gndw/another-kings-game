//! Stockpiles as the UI sees them: a storage building's (in its `BuildingView`), and a
//! settlement's, all its storage buildings put together (in the settlement views).

use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use super::ResourceAmountView;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockpileView {
    /// What it can hold, all resources together.
    pub capacity: u32,
    /// What it holds now, all resources together.
    pub used: u32,
    /// What it holds, resource by resource, in `resources.ron` order; only what it has some of.
    pub goods: Vec<ResourceAmountView>,
}

impl StockpileView {
    /// A stockpile holding `goods` (amount by resource entity), out of `capacity`.
    pub fn new(world: &World, capacity: u32, goods: &BTreeMap<Entity, u32>) -> Self {
        let mut held: Vec<_> = goods.iter().filter(|(_, n)| **n > 0).collect();
        held.sort_by_key(|(r, _)| world.get::<ResourceOrder>(**r).copied());
        StockpileView {
            capacity,
            used: goods.values().sum(),
            goods: held.into_iter().filter_map(|(&r, &n)| ResourceAmountView::of(world, r, n)).collect(),
        }
    }

    /// Everything a settlement's storage buildings hold together, out of their capacity together.
    pub fn of_settlement(world: &World, settlement: Entity) -> Self {
        let mut capacity = 0;
        let mut goods = BTreeMap::new();
        for building in world.get::<SettlementBuildings>(settlement).into_iter().flat_map(|bs| bs.iter()) {
            let Some(stockpile) = world.get::<BuildingStockpile>(building) else { continue };
            capacity += storage_capacity(world, building).unwrap_or(0);
            for (&r, &n) in &stockpile.0 {
                *goods.entry(r).or_insert(0) += n;
            }
        }
        Self::new(world, capacity, &goods)
    }
}

/// How much a storage building holds at its level and count; `None` if it stores nothing.
pub fn storage_capacity(world: &World, building: Entity) -> Option<u32> {
    let b = world.get_entity(building).ok()?;
    let kind = world.get_entity(b.get::<BuildingOfKind>()?.0).ok()?;
    let m = kind.get::<BuildingKindUpgrades>()?.scaled(b.get::<BuildingLevel>()?.0, b.get::<BuildingCount>()?.0)?;
    Some(scale(kind.get::<BuildingKindCapacity>()?.0, m.capacity))
}
