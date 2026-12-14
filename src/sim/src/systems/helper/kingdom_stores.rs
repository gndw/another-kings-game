//! Not a system: what the trading systems share. `KingdomStores` lets them look into, take from and
//! fill the storehouses of a kingdom's towns.

use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;

use crate::components::*;

/// One town of a kingdom, as its steward sees it.
pub struct Town {
    pub settlement: Entity,
    /// The storage building that keeps its reserves.
    pub keeper: Entity,
    /// Its storehouses, in order, with their capacity.
    pub stores: Vec<(Entity, u32)>,
}

#[derive(SystemParam)]
pub struct KingdomStores<'w, 's> {
    kingdoms: Query<'w, 's, &'static KingdomSettlements>,
    settlements: Query<'w, 's, &'static SettlementBuildings>,
    buildings: Query<'w, 's, (&'static BuildingOfKind, &'static BuildingCount)>,
    kinds: Query<'w, 's, (Option<&'static BuildingKindCapacity>, Has<BuildingKindReserveDays>)>,
    stockpiles: Query<'w, 's, &'static mut BuildingStockpile>,
    keepers: Query<
        'w,
        's,
        (
            &'static mut BuildingDemands,
            &'static mut BuildingExpected,
            &'static mut BuildingDeliveries,
            &'static BuildingNeeds,
            &'static BuildingReserves,
            &'static BuildingProvisions,
        ),
    >,
}

impl KingdomStores<'_, '_> {
    /// The kingdom's towns that keep reserves.
    pub fn towns(&self, kingdom: Entity) -> Vec<Town> {
        let Ok(settlements) = self.kingdoms.get(kingdom) else { return Vec::new() };
        settlements.settlements().iter().filter_map(|&settlement| self.town(settlement)).collect()
    }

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
        self.keepers.get(town.keeper).ok().and_then(|(_, _, _, n, _, _)| n.households.get(&resource).copied()).unwrap_or(0)
    }

    /// How much more the town's storehouses have room for of what it needs, all resources together, besides what
    /// is on its way to them. Its surplus doesn't count: it makes way, and lies outside if need be (`overflow`).
    pub fn room(&self, town: &Town) -> u32 {
        let expected: u32 = self.keepers.get(town.keeper).map_or(0, |(_, e, _, _, _, _)| e.0.values().sum());
        let capacity: u32 = town.stores.iter().map(|&(_, capacity)| capacity).sum();
        let needed: u32 = self.goods(town).into_iter().map(|(r, n)| n.min(self.provisions(town, r))).sum();
        capacity.saturating_sub(needed + expected)
    }

    /// What is on its way to the town's storehouses.
    pub fn expected(&self, town: &Town, resource: Entity) -> u32 {
        self.keepers.get(town.keeper).ok().and_then(|(_, e, _, _, _, _)| e.0.get(&resource).copied()).unwrap_or(0)
    }

    /// How many days the town can live on what it holds and what is on its way.
    pub fn days_left(&self, town: &Town, resource: Entity) -> f32 {
        let uses = self.keepers.get(town.keeper).ok().and_then(|(_, _, _, n, _, _)| n.total().get(&resource).copied()).unwrap_or(0);
        (self.held(town, resource) + self.expected(town, resource)) as f32 / uses.max(1) as f32
    }

    pub fn reserve(&self, town: &Town, resource: Entity) -> u32 {
        self.keepers.get(town.keeper).ok().and_then(|(_, _, _, _, r, _)| r.0.get(&resource).copied()).unwrap_or(0)
    }

    pub fn provisions(&self, town: &Town, resource: Entity) -> u32 {
        self.keepers.get(town.keeper).ok().and_then(|(_, _, _, _, _, p)| p.0.get(&resource).copied()).unwrap_or(0)
    }

    pub fn demands(&self, town: &Town) -> BTreeMap<Entity, u32> {
        self.keepers.get(town.keeper).map(|(d, _, _, _, _, _)| d.0.clone()).unwrap_or_default()
    }

    /// What the town holds of `resource` above its own reserve.
    pub fn surplus(&self, town: &Town, resource: Entity) -> u32 {
        self.held(town, resource).saturating_sub(self.reserve(town, resource))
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

    /// Like `withdraw`, to send it elsewhere.
    pub fn take(&mut self, town: &Town, resource: Entity, amount: u32) -> u32 {
        let sent = self.withdraw(town, resource, amount);
        if let Ok((_, _, mut deliveries, _, _, _)) = self.keepers.get_mut(town.keeper) {
            deliveries.leave(resource, sent);
        }
        sent
    }

    /// Like `store`, for what arrives from `origin`.
    pub fn put(&mut self, town: &Town, resource: Entity, amount: u32, origin: Origin) {
        self.store(town, resource, amount);
        if let Ok((_, _, mut deliveries, _, _, _)) = self.keepers.get_mut(town.keeper) {
            deliveries.arrive(resource, amount, origin);
        }
    }

    /// Note that `amount` is on its way to the town, which demands that much less.
    pub fn expect(&mut self, town: &Town, resource: Entity, amount: u32) {
        if let Ok((mut demands, mut expected, _, _, _, _)) = self.keepers.get_mut(town.keeper) {
            *expected.0.entry(resource).or_default() += amount;
            match demands.0.get(&resource).map_or(0, |d| d.saturating_sub(amount)) {
                0 => demands.0.remove(&resource),
                left => demands.0.insert(resource, left),
            };
        }
    }

    /// How much of `resource` the towns together can give from above their own reserves.
    pub fn exportable(&self, towns: &[Town], resource: Entity) -> u32 {
        towns.iter().map(|t| self.surplus(t, resource)).sum()
    }

    /// How much the towns together hold or expect of `resource`, against their reserves: 1 when they are full.
    pub fn stocked(&self, towns: &[Town], resource: Entity) -> f64 {
        let held: u32 = towns.iter().map(|t| self.held(t, resource) + self.expected(t, resource)).sum();
        let reserve: u32 = towns.iter().map(|t| self.reserve(t, resource)).sum();
        held as f64 / reserve.max(1) as f64
    }

    /// The `(resource, amount)`s in the order to buy them: what the towns are shortest of, against
    /// their reserves, first.
    pub fn most_urgent_first(&self, towns: &[Town], demand: &BTreeMap<Entity, u32>) -> Vec<(Entity, u32)> {
        let mut order: Vec<(Entity, u32)> = demand.iter().map(|(&r, &n)| (r, n)).collect();
        order.sort_by(|a, b| self.stocked(towns, a.0).total_cmp(&self.stocked(towns, b.0)));
        order
    }
}

/// What `amount` of something costs at `price` each, in whole smallest coins.
pub fn cost(amount: u32, price: f64) -> u64 {
    (amount as f64 * price).round() as u64
}

/// How much of something `money` buys at `price` each.
pub fn affordable(money: u64, price: f64) -> u32 {
    (money as f64 / price).floor() as u32
}
