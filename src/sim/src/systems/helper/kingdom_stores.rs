use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;

use crate::components::*;

pub struct Town {
    pub settlement: Entity,
    pub keeper: Entity,
    pub stores: Vec<(Entity, u32)>,
}

#[derive(SystemParam)]
pub struct KingdomStores<'w, 's> {
    settlements: Query<'w, 's, &'static SettlementBuildings>,
    buildings: Query<'w, 's, (&'static BuildingOfKind, &'static BuildingCount, Has<BuildingReserveDays>)>,
    kinds: Query<'w, 's, &'static BuildingKindCapacity>,
    stockpiles: Query<'w, 's, &'static mut BuildingStockpile>,
    keepers: Query<'w, 's, &'static BuildingNeeds>,
    reserves: Query<'w, 's, &'static BuildingReserves>,
}

impl KingdomStores<'_, '_> {
    pub fn town(&self, settlement: Entity) -> Option<Town> {
        let mut keeper = None;
        let mut stores = Vec::new();
        for building in self.settlements.get(settlement).ok()?.iter() {
            let Ok((of_kind, count, keeps)) = self.buildings.get(building) else { continue };
            if keeps {
                keeper.get_or_insert(building);
            }
            if let Ok(c) = self.kinds.get(of_kind.0) {
                stores.push((building, c.0 * count.0));
            }
        }
        Some(Town { settlement, keeper: keeper?, stores })
    }

    pub fn held(&self, town: &Town, resource: Entity) -> u32 {
        town.stores.iter().filter_map(|&(s, _)| self.stockpiles.get(s).ok()).map(|s| s.get(resource)).sum()
    }

    pub fn goods(&self, town: &Town) -> BTreeMap<Entity, u32> {
        let mut goods = BTreeMap::new();
        for stockpile in town.stores.iter().filter_map(|&(s, _)| self.stockpiles.get(s).ok()) {
            for (&r, &n) in &stockpile.0 {
                *goods.entry(r).or_default() += n;
            }
        }
        goods
    }

    pub fn spare(&self, town: &Town, resource: Entity) -> u32 {
        let reserve = self.reserves.get(town.keeper).ok().and_then(|r| r.0.get(&resource).copied()).unwrap_or(0);
        self.held(town, resource).saturating_sub(reserve)
    }

    pub fn household_needs(&self, town: &Town, resource: Entity) -> u32 {
        self.keepers.get(town.keeper).ok().and_then(|n| n.households.get(&resource).copied()).unwrap_or(0)
    }

    pub fn withdraw(&mut self, town: &Town, resource: Entity, amount: u32) -> u32 {
        let mut owed = amount;
        for &(store, _) in &town.stores {
            if let Ok(mut stockpile) = self.stockpiles.get_mut(store) {
                owed -= stockpile.take(resource, owed);
            }
        }
        amount - owed
    }

    pub fn store(&mut self, town: &Town, resource: Entity, amount: u32) {
        let mut unplaced = amount;
        for &(store, capacity) in &town.stores {
            if let Ok(mut stockpile) = self.stockpiles.get_mut(store) {
                unplaced -= stockpile.put(resource, unplaced, capacity);
            }
        }
        if let Ok(mut stockpile) = self.stockpiles.get_mut(town.keeper) {
            stockpile.put(resource, unplaced, u32::MAX);
        }
    }
}
