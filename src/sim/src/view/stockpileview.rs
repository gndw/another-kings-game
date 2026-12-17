use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use super::ResourceAmountView;
use crate::systems::kept_rooms;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockpileView {
    pub capacity: u32,
    pub used: u32,
    pub goods: Vec<ResourceAmountView>,
    pub reserve_room: u32,
    pub reserved: u32,
    pub reserved_goods: Vec<ResourceAmountView>,
}

impl StockpileView {
    pub fn new(world: &World, capacity: u32, goods: &BTreeMap<Entity, u32>, rooms: &BTreeMap<Entity, u32>) -> Self {
        let free: BTreeMap<Entity, u32> = rooms
            .iter()
            .map(|(&r, &room)| (r, room.saturating_sub(goods.get(&r).copied().unwrap_or(0))))
            .collect();
        StockpileView {
            capacity,
            used: goods.values().sum(),
            goods: Self::listed(world, goods),
            reserve_room: rooms.values().sum(),
            reserved: free.values().sum(),
            reserved_goods: Self::listed(world, &free),
        }
    }

    fn listed(world: &World, amounts: &BTreeMap<Entity, u32>) -> Vec<ResourceAmountView> {
        let mut some: Vec<_> = amounts.iter().filter(|(_, n)| **n > 0).collect();
        some.sort_by_key(|(r, _)| world.get::<ResourceOrder>(**r).copied());
        some.into_iter().filter_map(|(&r, &n)| ResourceAmountView::of(world, r, n)).collect()
    }

    pub fn of_settlement(world: &World, settlement: Entity) -> Self {
        let mut capacity = 0;
        let mut goods = BTreeMap::new();
        let mut rooms = BTreeMap::new();
        for building in world.get::<SettlementBuildings>(settlement).into_iter().flat_map(|bs| bs.iter()) {
            let Some(stockpile) = world.get::<BuildingStockpile>(building) else { continue };
            let held = storage_capacity(world, building).unwrap_or(0);
            capacity += held;
            for (&r, &n) in &stockpile.0 {
                *goods.entry(r).or_insert(0) += n;
            }
            for (r, n) in kept_rooms(held, world.get::<BuildingReserves>(building)) {
                *rooms.entry(r).or_insert(0) += n;
            }
        }
        Self::new(world, capacity, &goods, &rooms)
    }
}

pub fn storage_capacity(world: &World, building: Entity) -> Option<u32> {
    let b = world.get_entity(building).ok()?;
    let kind = world.get_entity(b.get::<BuildingOfKind>()?.0).ok()?;
    Some(kind.get::<BuildingKindCapacity>()?.0 * b.get::<BuildingCount>()?.0)
}
