use bevy_ecs::prelude::*;

use crate::components::*;
use crate::events::BuildingProduced;
use crate::messages::{Action, ActionMessage};

/// What a town administration can do with goods a building has produced. For now it can only
/// store them; selling, shipping and the like come later, as more variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogisticsAction {
    /// Put them into the settlement's storehouses, the first with room first.
    Store,
}

/// The administration's choice for `amount` of `resource` from `building`.
pub fn deciding_logistics(_building: Entity, _resource: Entity, _amount: u32) -> LogisticsAction {
    LogisticsAction::Store
}

/// Observer of [`BuildingProduced`]: the town administration of the building's settlement, if it
/// is active today, collects what the building holds of each resource it produced (this
/// day's output and anything left from before) and does what [`deciding_logistics`] says with
/// it. It keeps room in the storehouses for its town's reserves (`BuildingReserves`): goods
/// may not fill the room still owed to the reserve of another resource, so food can always come
/// in, however much stone or ore piles up; and goods the town keeps no reserve of may fill at most
/// `BuildingKindUnneededGoodsShare` of the storehouses' capacity. What it can't place stays in the building's internal storage for next time. An inactive
/// administration collects nothing. Writes `Delivered` for each storehouse that got something.
pub fn administering_production(
    produced: On<BuildingProduced>,
    owners: Query<&BuildingSettlement>,
    settlements: Query<&SettlementBuildings>,
    buildings: Query<(&BuildingOfKind, &BuildingLevel, &BuildingCount, &BuildingStatus)>,
    kinds: Query<(&BuildingKindUpgrades, Option<&BuildingKindCapacity>, Option<&BuildingKindUnneededGoodsShare>)>,
    mut stockpiles: Query<&mut BuildingStockpile>,
    mut internals: Query<&mut BuildingInternalStorage>,
    reserves: Query<&BuildingReserves>,
    mut log: MessageWriter<ActionMessage>,
) {
    let building = produced.entity;
    let Ok(owner) = owners.get(building) else { return };
    let Ok(settlement_buildings) = settlements.get(owner.0) else { return };

    let mut active_administration = false;
    let mut town_reserves = None;
    let mut unneeded_share = 1.0;
    let mut stores = Vec::new();
    for b in settlement_buildings.iter() {
        let Ok((of_kind, level, count, status)) = buildings.get(b) else { continue };
        let Ok((upgrades, capacity, unneeded)) = kinds.get(of_kind.0) else { continue };
        if let (Some(unneeded), BuildingStatus::Active) = (unneeded, status) {
            active_administration = true;
            town_reserves = reserves.get(b).ok();
            unneeded_share = unneeded.0;
        }
        if let (Some(c), Some(m)) = (capacity, upgrades.scaled(level.0, count.0)) {
            stores.push((b, scale(c.0, m.capacity)));
        }
    }
    if !active_administration {
        return;
    }

    let Ok(mut storage) = internals.get_mut(building) else { return };
    // What each store got, resource by resource.
    let mut stocked: Vec<Vec<(Entity, u32)>> = vec![Vec::new(); stores.len()];
    for good in &produced.goods {
        let held = storage.get(good.resource);
        if held == 0 {
            continue;
        }
        match deciding_logistics(building, good.resource, held) {
            LogisticsAction::Store => {
                // The room owed to the reserves of other resources stays free.
                let owed: u32 = town_reserves.map_or(0, |reserves| {
                    reserves
                        .0
                        .iter()
                        .filter(|&(&r, _)| r != good.resource)
                        .map(|(&r, &reserve)| {
                            let have: u32 = stores.iter().filter_map(|&(s, _)| stockpiles.get(s).ok()).map(|s| s.get(r)).sum();
                            reserve.saturating_sub(have)
                        })
                        .sum()
                });
                let room: u32 = stores
                    .iter()
                    .filter_map(|&(s, capacity)| stockpiles.get(s).ok().map(|st| capacity.saturating_sub(st.total())))
                    .sum();
                let mut left = held.min(room.saturating_sub(owed));
                // Goods the town keeps no reserve of stay within their share of the capacity.
                if town_reserves.is_some_and(|r| !r.0.contains_key(&good.resource)) {
                    let capacity: u32 = stores.iter().map(|&(_, c)| c).sum();
                    let unneeded_held: u32 = stores
                        .iter()
                        .filter_map(|&(s, _)| stockpiles.get(s).ok())
                        .flat_map(|s| s.0.iter())
                        .filter(|(r, _)| town_reserves.is_some_and(|t| !t.0.contains_key(r)))
                        .map(|(_, &n)| n)
                        .sum();
                    left = left.min(((capacity as f32 * unneeded_share) as u32).saturating_sub(unneeded_held));
                }
                let moving = left;
                for (i, &(store, capacity)) in stores.iter().enumerate() {
                    if let Ok(mut stockpile) = stockpiles.get_mut(store) {
                        let put = stockpile.put(good.resource, left, capacity);
                        left -= put;
                        stocked[i].push((good.resource, put));
                    }
                }
                storage.take(good.resource, moving - left);
            }
        }
    }
    for (&(store, _), goods) in stores.iter().zip(stocked) {
        log.write_batch(ActionMessage::of(building, goods, |goods| Action::Delivered { to: store, goods }));
    }
}
