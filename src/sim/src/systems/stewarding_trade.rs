use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};

/// One town of the kingdom, as the steward sees it.
struct Town {
    settlement: Entity,
    administration: Entity,
    /// Its storehouses, in order, with their capacity.
    stores: Vec<(Entity, u32)>,
}

/// The steward's office of each kingdom's capital, last in [`OnDay`](super::OnDay), after
/// [`assessing_demands`](super::assessing_demands): if it is active, it goes through the
/// kingdom's towns in order and fills each one's demands from the others' surplus (what their
/// storehouses hold above their own reserve), the largest surplus first, as far as the
/// receiving storehouses have room. Goods arrive the same day. Each shipment writes `Shipped`
/// on the sending town and `Received` on the receiving one, and lowers the demand it filled.
pub fn stewarding_trade(
    stewards: Query<(&BuildingOfKind, &BuildingStatus, &BuildingSettlement)>,
    stewardship: Query<(), With<BuildingKindStewardship>>,
    capitals: Query<&SettlementCapitalOf>,
    kingdoms: Query<&KingdomSettlements>,
    settlements: Query<&SettlementBuildings>,
    buildings: Query<(&BuildingOfKind, &BuildingLevel, &BuildingCount)>,
    kinds: Query<(&BuildingKindUpgrades, Option<&BuildingKindCapacity>, Has<BuildingKindAdministration>)>,
    mut stockpiles: Query<&mut BuildingStockpile>,
    mut administrations: Query<(&mut BuildingDemands, &BuildingReserves)>,
    mut log: MessageWriter<ActionMessage>,
) {
    for (of_kind, status, located) in &stewards {
        if !stewardship.contains(of_kind.0) || *status != BuildingStatus::Active {
            continue;
        }
        let Ok(capital_of) = capitals.get(located.0) else { continue };
        let Ok(kingdom_settlements) = kingdoms.get(capital_of.get()) else { continue };

        // The kingdom's towns that have an administration.
        let towns: Vec<Town> = kingdom_settlements
            .settlements()
            .iter()
            .filter_map(|&settlement| {
                let mut administration = None;
                let mut stores = Vec::new();
                for building in settlements.get(settlement).ok()?.iter() {
                    let Ok((of_kind, level, count)) = buildings.get(building) else { continue };
                    let Ok((upgrades, capacity, administers)) = kinds.get(of_kind.0) else { continue };
                    if administers {
                        administration.get_or_insert(building);
                    }
                    if let (Some(c), Some(m)) = (capacity, upgrades.scaled(level.0, count.0)) {
                        stores.push((building, scale(c.0, m.capacity)));
                    }
                }
                Some(Town { settlement, administration: administration?, stores })
            })
            .collect();

        for to in 0..towns.len() {
            let Ok((demands, _)) = administrations.get(towns[to].administration) else { continue };
            let wants: Vec<(Entity, u32)> = demands.0.iter().map(|(&r, &n)| (r, n)).collect();
            for (resource, want) in wants {
                // Who can spare it, the most first.
                let mut suppliers: Vec<(usize, u32)> = (0..towns.len())
                    .filter(|&from| from != to)
                    .map(|from| (from, surplus(&towns[from], resource, &stockpiles, &administrations)))
                    .filter(|&(_, n)| n > 0)
                    .collect();
                suppliers.sort_by(|a, b| b.1.cmp(&a.1));

                let mut left = want;
                for (from, spare) in suppliers {
                    let amount = left.min(spare).min(room(&towns[to], &stockpiles));
                    if amount == 0 {
                        break;
                    }
                    let mut owed = amount;
                    for &(store, _) in &towns[from].stores {
                        if let Ok(mut stockpile) = stockpiles.get_mut(store) {
                            owed -= stockpile.take(resource, owed);
                        }
                    }
                    let sent = amount - owed;
                    let mut unplaced = sent;
                    for &(store, capacity) in &towns[to].stores {
                        if let Ok(mut stockpile) = stockpiles.get_mut(store) {
                            unplaced -= stockpile.put(resource, unplaced, capacity);
                        }
                    }
                    left -= sent;
                    let goods = [(resource, sent)];
                    log.write_batch(ActionMessage::of(towns[from].administration, goods, |goods| Action::Shipped {
                        to: towns[to].settlement,
                        goods,
                    }));
                    log.write_batch(ActionMessage::of(towns[to].administration, goods, |goods| Action::Received {
                        from: towns[from].settlement,
                        goods,
                    }));
                }
                if let Ok((mut demands, _)) = administrations.get_mut(towns[to].administration) {
                    match left {
                        0 => demands.0.remove(&resource),
                        n => demands.0.insert(resource, n),
                    };
                }
            }
        }
    }
}

/// What `town`'s storehouses hold of `resource` above the reserve its administration keeps.
fn surplus(
    town: &Town,
    resource: Entity,
    stockpiles: &Query<&mut BuildingStockpile>,
    administrations: &Query<(&mut BuildingDemands, &BuildingReserves)>,
) -> u32 {
    let held: u32 = town.stores.iter().filter_map(|&(s, _)| stockpiles.get(s).ok()).map(|s| s.get(resource)).sum();
    let reserve = administrations.get(town.administration).ok().and_then(|(_, r)| r.0.get(&resource).copied()).unwrap_or(0);
    held.saturating_sub(reserve)
}

/// How much more `town`'s storehouses can take, all resources together.
fn room(town: &Town, stockpiles: &Query<&mut BuildingStockpile>) -> u32 {
    town.stores
        .iter()
        .filter_map(|&(s, capacity)| stockpiles.get(s).ok().map(|st| capacity.saturating_sub(st.total())))
        .sum()
}
