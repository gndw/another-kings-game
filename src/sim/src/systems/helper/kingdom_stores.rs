//! Not a system: what the systems that move goods share. `KingdomStores` lets them look into, take from and
//! fill a town's storehouses.

use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;

use crate::components::*;

/// A town and its storehouses.
pub struct Town {
    pub settlement: Entity,
    /// The storage building that keeps its reserves.
    pub keeper: Entity,
    /// Its storehouses, in order, with their capacity.
    pub stores: Vec<(Entity, u32)>,
}

#[derive(SystemParam)]
pub struct KingdomStores<'w, 's> {
    settlements: Query<'w, 's, &'static SettlementBuildings>,
    buildings: Query<'w, 's, (&'static BuildingOfKind, &'static BuildingCount)>,
    kinds: Query<'w, 's, (Option<&'static BuildingKindCapacity>, Has<BuildingKindReserveDays>)>,
    stockpiles: Query<'w, 's, &'static mut BuildingStockpile>,
    keepers: Query<'w, 's, (&'static mut BuildingDemands, &'static mut BuildingExpected, &'static BuildingNeeds)>,
}

impl KingdomStores<'_, '_> {
    /// One town, if it keeps reserves.
    pub fn town(&self, settlement: Entity) -> Option<Town> {
        let mut keeper = None;
        let mut stores = Vec::new();
        for building in self.settlements.get(settlement).ok()?.iter() {
            let Ok((of_kind, count)) = self.buildings.get(building) else { continue };
            let Ok((capacity, keeps)) = self.kinds.get(of_kind.0) else { continue };
            if keeps {
                keeper.get_or_insert(building);
            }
            if let Some(c) = capacity {
                stores.push((building, c.0 * count.0));
            }
        }
        Some(Town { settlement, keeper: keeper?, stores })
    }

    /// What the town's storehouses hold of `resource`.
    pub fn held(&self, town: &Town, resource: Entity) -> u32 {
        town.stores.iter().filter_map(|&(s, _)| self.stockpiles.get(s).ok()).map(|s| s.get(resource)).sum()
    }

    /// Everything the town's storehouses hold, by resource.
    pub fn goods(&self, town: &Town) -> BTreeMap<Entity, u32> {
        let mut goods = BTreeMap::new();
        for stockpile in town.stores.iter().filter_map(|&(s, _)| self.stockpiles.get(s).ok()) {
            for (&r, &n) in &stockpile.0 {
                *goods.entry(r).or_default() += n;
            }
        }
        goods
    }

    /// What the town's households buy of `resource` a day.
    pub fn household_needs(&self, town: &Town, resource: Entity) -> u32 {
        self.keepers.get(town.keeper).ok().and_then(|(_, _, n)| n.households.get(&resource).copied()).unwrap_or(0)
    }

    /// Take up to `amount` out of the town's storehouses, in order, for use in the town; returns how much came
    /// out.
    pub fn withdraw(&mut self, town: &Town, resource: Entity, amount: u32) -> u32 {
        let mut owed = amount;
        for &(store, _) in &town.stores {
            if let Ok(mut stockpile) = self.stockpiles.get_mut(store) {
                owed -= stockpile.take(resource, owed);
            }
        }
        amount - owed
    }

    /// Put `amount`, made in the town, into its storehouses, in order. They take all of it: what doesn't fit lies
    /// outside the one that keeps its reserves, and is soon lost (`rotting_stockpiles`).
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

    /// Note that `amount` is on its way to the town, which demands that much less.
    pub fn expect(&mut self, town: &Town, resource: Entity, amount: u32) {
        if let Ok((mut demands, mut expected, _)) = self.keepers.get_mut(town.keeper) {
            *expected.0.entry(resource).or_default() += amount;
            match demands.0.get(&resource).map_or(0, |d| d.saturating_sub(amount)) {
                0 => demands.0.remove(&resource),
                left => demands.0.insert(resource, left),
            };
        }
    }
}
