//! Not a system: what the trading systems share. `KingdomStores` lets them look into, take from and
//! fill the storehouses of a kingdom's towns.

use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;

use crate::components::*;
use crate::messages::{Action, ActionMessage};

/// One town of a kingdom, as its steward sees it.
pub struct Town {
    pub settlement: Entity,
    pub administration: Entity,
    /// Its storehouses, in order, with their capacity.
    pub stores: Vec<(Entity, u32)>,
}

#[derive(SystemParam)]
pub struct KingdomStores<'w, 's> {
    kingdoms: Query<'w, 's, &'static KingdomSettlements>,
    settlements: Query<'w, 's, &'static SettlementBuildings>,
    buildings: Query<'w, 's, (&'static BuildingOfKind, &'static BuildingCount)>,
    kinds: Query<'w, 's, (Option<&'static BuildingKindCapacity>, Has<BuildingKindAdministration>)>,
    stockpiles: Query<'w, 's, &'static mut BuildingStockpile>,
    administrations: Query<'w, 's, (&'static mut BuildingDemands, &'static BuildingReserves, &'static BuildingProvisions, &'static mut BuildingDeliveries)>,
}

impl KingdomStores<'_, '_> {
    /// The kingdom's towns that have an administration.
    pub fn towns(&self, kingdom: Entity) -> Vec<Town> {
        let Ok(settlements) = self.kingdoms.get(kingdom) else { return Vec::new() };
        settlements.settlements().iter().filter_map(|&settlement| self.town(settlement)).collect()
    }

    fn town(&self, settlement: Entity) -> Option<Town> {
        let mut administration = None;
        let mut stores = Vec::new();
        for building in self.settlements.get(settlement).ok()?.iter() {
            let Ok((of_kind, count)) = self.buildings.get(building) else { continue };
            let Ok((capacity, administers)) = self.kinds.get(of_kind.0) else { continue };
            if administers {
                administration.get_or_insert(building);
            }
            if let Some(c) = capacity {
                stores.push((building, c.0 * count.0));
            }
        }
        Some(Town { settlement, administration: administration?, stores })
    }

    /// What the town's storehouses hold of `resource`.
    pub fn held(&self, town: &Town, resource: Entity) -> u32 {
        town.stores.iter().filter_map(|&(s, _)| self.stockpiles.get(s).ok()).map(|s| s.get(resource)).sum()
    }

    /// How much more the town's storehouses can take, all resources together.
    pub fn room(&self, town: &Town) -> u32 {
        town.stores
            .iter()
            .filter_map(|&(s, capacity)| self.stockpiles.get(s).ok().map(|st| capacity.saturating_sub(st.total())))
            .sum()
    }

    pub fn reserve(&self, town: &Town, resource: Entity) -> u32 {
        self.administrations.get(town.administration).ok().and_then(|(_, r, _, _)| r.0.get(&resource).copied()).unwrap_or(0)
    }

    pub fn provisions(&self, town: &Town, resource: Entity) -> u32 {
        self.administrations.get(town.administration).ok().and_then(|(_, _, p, _)| p.0.get(&resource).copied()).unwrap_or(0)
    }

    pub fn demands(&self, town: &Town) -> BTreeMap<Entity, u32> {
        self.administrations.get(town.administration).map(|(d, _, _, _)| d.0.clone()).unwrap_or_default()
    }

    /// What the town holds of `resource` above its own reserve.
    pub fn surplus(&self, town: &Town, resource: Entity) -> u32 {
        self.held(town, resource).saturating_sub(self.reserve(town, resource))
    }

    /// Take up to `amount` out of the town's storehouses, in order, to send it elsewhere; returns how
    /// much came out.
    pub fn take(&mut self, town: &Town, resource: Entity, amount: u32) -> u32 {
        let mut owed = amount;
        for &(store, _) in &town.stores {
            if let Ok(mut stockpile) = self.stockpiles.get_mut(store) {
                owed -= stockpile.take(resource, owed);
            }
        }
        let sent = amount - owed;
        if let Ok((_, _, _, mut deliveries)) = self.administrations.get_mut(town.administration) {
            deliveries.leave(resource, sent);
        }
        sent
    }

    /// Put up to `amount`, arriving from `origin`, into the town's storehouses, in order, and lower its
    /// demand by what went in; returns how much did.
    pub fn put(&mut self, town: &Town, resource: Entity, amount: u32, origin: Origin) -> u32 {
        let mut unplaced = amount;
        for &(store, capacity) in &town.stores {
            if let Ok(mut stockpile) = self.stockpiles.get_mut(store) {
                unplaced -= stockpile.put(resource, unplaced, capacity);
            }
        }
        let placed = amount - unplaced;
        if let Ok((mut demands, _, _, mut deliveries)) = self.administrations.get_mut(town.administration) {
            deliveries.arrive(resource, placed, origin);
            match demands.0.get(&resource).map_or(0, |d| d.saturating_sub(placed)) {
                0 => demands.0.remove(&resource),
                left => demands.0.insert(resource, left),
            };
        }
        placed
    }

    /// How much of `resource` the towns together can give from above their own reserves.
    pub fn exportable(&self, towns: &[Town], resource: Entity) -> u32 {
        towns.iter().map(|t| self.surplus(t, resource)).sum()
    }

    /// How much of `resource` the towns together demand and have room for.
    pub fn importable(&self, towns: &[Town], resource: Entity) -> u32 {
        towns.iter().map(|t| self.demands(t).get(&resource).copied().unwrap_or(0).min(self.room(t))).sum()
    }

    /// Take `amount` (at most `exportable`) from the towns with the largest surplus first, noting in
    /// `shipments` what each sent to the settlement `to`.
    pub fn export(&mut self, towns: &[Town], resource: Entity, amount: u32, to: Entity, shipments: &mut Shipments) {
        let mut order: Vec<(&Town, u32)> = towns.iter().map(|t| (t, self.surplus(t, resource))).collect();
        order.sort_by(|a, b| b.1.cmp(&a.1));
        let mut left = amount;
        for (town, surplus) in order {
            let sent = self.take(town, resource, left.min(surplus));
            left -= sent;
            if town.settlement != to {
                shipments.sent.entry((town.administration, to)).or_default().push((resource, sent));
            }
        }
    }

    /// Give `amount` (at most `importable`) to the towns that demand it, noting in `shipments` what
    /// each got from the settlement `from`, where they came in from `origin`.
    pub fn import(&mut self, towns: &[Town], resource: Entity, amount: u32, from: Entity, origin: Origin, shipments: &mut Shipments) {
        let mut left = amount;
        for town in towns {
            let want = self.demands(town).get(&resource).copied().unwrap_or(0);
            if want == 0 {
                continue;
            }
            let got = self.put(town, resource, left.min(want), origin);
            left -= got;
            if town.settlement != from {
                shipments.received.entry((town.administration, from)).or_default().push((resource, got));
            }
        }
    }

    /// The `(resource, amount)`s in the order to buy them: what the towns are shortest of, against
    /// their reserves, first.
    pub fn most_urgent_first(&self, towns: &[Town], demand: &BTreeMap<Entity, u32>) -> Vec<(Entity, u32)> {
        let stocked = |r: Entity| {
            let held: u32 = towns.iter().map(|t| self.held(t, r)).sum();
            let reserve: u32 = towns.iter().map(|t| self.reserve(t, r)).sum();
            held as f64 / reserve.max(1) as f64
        };
        let mut order: Vec<(Entity, u32)> = demand.iter().map(|(&r, &n)| (r, n)).collect();
        order.sort_by(|a, b| stocked(a.0).total_cmp(&stocked(b.0)));
        order
    }
}

/// Goods moved between towns, by administration and the settlement at the other end, so that a day's
/// trade is one log entry for each pair.
#[derive(Default)]
pub struct Shipments {
    sent: BTreeMap<(Entity, Entity), Vec<(Entity, u32)>>,
    received: BTreeMap<(Entity, Entity), Vec<(Entity, u32)>>,
}

impl Shipments {
    pub fn log(self, log: &mut MessageWriter<ActionMessage>) {
        for ((administration, to), goods) in self.sent {
            log.write_batch(ActionMessage::of(administration, goods, |goods| Action::Shipped { to, goods }));
        }
        for ((administration, from), goods) in self.received {
            log.write_batch(ActionMessage::of(administration, goods, |goods| Action::Received { from, goods }));
        }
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
