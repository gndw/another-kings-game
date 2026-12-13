use bevy_ecs::prelude::*;

use crate::components::*;
use crate::events::BuildingProduced;
use crate::messages::{Action, ActionMessage};

pub fn administering_production(
    produced: On<BuildingProduced>,
    owners: Query<&BuildingSettlement>,
    settlements: Query<&SettlementBuildings>,
    buildings: Query<(&BuildingOfKind, &BuildingCount)>,
    kinds: Query<(Option<&BuildingKindCapacity>, Option<&BuildingKindUnneededGoodsShare>)>,
    mut stockpiles: Query<&mut BuildingStockpile>,
    mut internals: Query<&mut BuildingInternalStorage>,
    mut administrations: Query<(&BuildingReserves, &mut BuildingLogistics)>,
    mut log: MessageWriter<ActionMessage>,
) {
    // Find the building that produced, and the other buildings of its settlement.
    let building = produced.entity;
    let Ok(owner) = owners.get(building) else { return };
    let Ok(settlement_buildings) = settlements.get(owner.0) else { return };

    // Look through the town for its administration (with its limit on unneeded goods) and its storehouses (with their capacity).
    let mut administration = None;
    let mut unneeded_share = 1.0;
    let mut stores = Vec::new();
    for b in settlement_buildings.iter() {
        let Ok((of_kind, count)) = buildings.get(b) else { continue };
        let Ok((capacity, unneeded)) = kinds.get(of_kind.0) else { continue };
        if let Some(unneeded) = unneeded {
            administration = Some(b);
            unneeded_share = unneeded.0;
        }
        if let Some(c) = capacity {
            stores.push((b, c.0 * count.0));
        }
    }

    // What it keeps in reserve, and how many goods it can still move today. Nobody to collect the
    // goods, or nothing left: they wait in the building.
    let Some((town_reserves, mut logistics)) = administration.and_then(|a| administrations.get_mut(a).ok()) else { return };
    if logistics.left() == 0 {
        return;
    }

    // Goods are collected from the building's internal storage.
    let Ok(mut storage) = internals.get_mut(building) else { return };

    // What each store got, resource by resource.
    let mut stocked: Vec<Vec<(Entity, u32)>> = vec![Vec::new(); stores.len()];

    // Take each produced good in turn: all the building holds of it, with any left from before.
    for good in &produced.goods {
        let held = storage.get(good.resource);
        if held == 0 {
            continue;
        }

        // The room owed to the reserves of other resources stays free.
        let owed: u32 = town_reserves
            .0
            .iter()
            .filter(|&(&r, _)| r != good.resource)
            .map(|(&r, &reserve)| {
                let have: u32 = stores.iter().filter_map(|&(s, _)| stockpiles.get(s).ok()).map(|s| s.get(r)).sum();
                reserve.saturating_sub(have)
            })
            .sum();

        // Move what fits in the free room, less the room owed, as far as logistics go.
        let room: u32 = stores
            .iter()
            .filter_map(|&(s, capacity)| stockpiles.get(s).ok().map(|st| capacity.saturating_sub(st.total())))
            .sum();
        let mut left = held.min(room.saturating_sub(owed)).min(logistics.left());

        // Goods the town needs may fill their own reserve and an equal share of the room beyond all
        // the reserves, so a surplus of one (grain) never leaves no room for another (wood).
        if let Some(&reserve) = town_reserves.0.get(&good.resource) {
            let capacity: u32 = stores.iter().map(|&(_, c)| c).sum();
            let spare = capacity.saturating_sub(town_reserves.0.values().sum());
            let have: u32 = stores.iter().filter_map(|&(s, _)| stockpiles.get(s).ok()).map(|s| s.get(good.resource)).sum();
            left = left.min((reserve + spare / town_reserves.0.len() as u32).saturating_sub(have));
        }

        // Goods the town keeps no reserve of stay within their share of the capacity.
        if !town_reserves.0.contains_key(&good.resource) {
            let capacity: u32 = stores.iter().map(|&(_, c)| c).sum();
            let unneeded_held: u32 = stores
                .iter()
                .filter_map(|&(s, _)| stockpiles.get(s).ok())
                .flat_map(|s| s.0.iter())
                .filter(|(r, _)| !town_reserves.0.contains_key(r))
                .map(|(_, &n)| n)
                .sum();
            left = left.min(((capacity as f32 * unneeded_share) as u32).saturating_sub(unneeded_held));
        }

        // Fill the storehouses in order, then take what was placed out of the building.
        // What didn't fit stays there for next time.
        let moving = left;
        for (i, &(store, capacity)) in stores.iter().enumerate() {
            if let Ok(mut stockpile) = stockpiles.get_mut(store) {
                let put = stockpile.put(good.resource, left, capacity);
                left -= put;
                stocked[i].push((good.resource, put));
            }
        }
        storage.take(good.resource, moving - left);
        logistics.used += moving - left;
    }

    // Log a delivery for each storehouse that got something.
    for (&(store, _), goods) in stores.iter().zip(stocked) {
        log.write_batch(ActionMessage::of(building, goods, |goods| Action::Delivered { to: store, goods }));
    }
}
