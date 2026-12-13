use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};

pub fn collecting_production(
    settlements: Query<&SettlementBuildings>,
    buildings: Query<(&BuildingOfKind, &BuildingCount)>,
    kinds: Query<(Option<&BuildingKindCapacity>, Option<&BuildingKindUnneededGoodsShare>, Option<&BuildingKindProduces>)>,
    provisions: Query<&BuildingProvisions>,
    mut yards: Query<(&mut BuildingLogistics, &mut BuildingErrands)>,
    mut stockpiles: Query<&mut BuildingStockpile>,
    mut internals: Query<&mut BuildingInternalStorage>,
    mut log: MessageWriter<ActionMessage>,
) {
    for settlement_buildings in &settlements {
        // The town's carts. Without any, or with none left today, the goods wait where they were made.
        let Some(yard) = settlement_buildings.iter().find(|&b| yards.contains(b)) else { continue };
        let Ok((mut logistics, mut errands)) = yards.get_mut(yard) else { continue };
        if logistics.left() == 0 {
            continue;
        }

        // Look through the town for its storehouses, with their capacity and the limit on goods it doesn't
        // need, what it must keep until the next harvest (its provisions, so that there is room for a whole
        // harvest), and the goods waiting to be collected.
        let mut stores: Vec<(Entity, u32)> = Vec::new();
        let mut unneeded_share = 1.0;
        let mut town_provisions: BTreeMap<Entity, u32> = BTreeMap::new();
        let mut waiting: Vec<(Entity, Entity)> = Vec::new();
        for building in settlement_buildings.iter() {
            let Ok((of_kind, count)) = buildings.get(building) else { continue };
            let Ok((capacity, unneeded, produces)) = kinds.get(of_kind.0) else { continue };
            if let Some(c) = capacity {
                stores.push((building, c.0 * count.0));
            }
            if let (Some(unneeded), Ok(provisions)) = (unneeded, provisions.get(building)) {
                unneeded_share = unneeded.0;
                town_provisions = provisions.0.clone();
            }
            let Ok(storage) = internals.get(building) else { continue };
            waiting.extend(produces.into_iter().flat_map(|p| &p.0).filter(|a| storage.get(a.resource) > 0).map(|a| (building, a.resource)));
        }
        let held = |stockpiles: &Query<&mut BuildingStockpile>, resource: Entity| -> u32 {
            stores.iter().filter_map(|&(s, _)| stockpiles.get(s).ok()).map(|s| s.get(resource)).sum()
        };

        // The carts go first for what the town is shortest of, against its provisions; what it keeps none of
        // comes last.
        let stocked = |r: Entity| match town_provisions.get(&r) {
            Some(&keeps) => held(&stockpiles, r) as f32 / keeps.max(1) as f32,
            None => f32::INFINITY,
        };
        let mut waiting: Vec<(Entity, Entity, f32)> = waiting.into_iter().map(|(b, r)| (b, r, stocked(r))).collect();
        waiting.sort_by(|a, b| a.2.total_cmp(&b.2));

        for (building, resource, _) in waiting {
            let Ok(mut storage) = internals.get_mut(building) else { continue };

            // The room owed to the provisions of other resources stays free.
            let owed: u32 = town_provisions
                .iter()
                .filter(|&(&r, _)| r != resource)
                .map(|(&r, &keeps)| keeps.saturating_sub(held(&stockpiles, r)))
                .sum();

            // Move what fits in the free room, less the room owed, as far as the carts get.
            let room: u32 = stores
                .iter()
                .filter_map(|&(s, capacity)| stockpiles.get(s).ok().map(|st| capacity.saturating_sub(st.total())))
                .sum();
            let mut left = storage.get(resource).min(room.saturating_sub(owed)).min(logistics.left());

            // Goods the town needs may fill their own provisions and an equal share of the room beyond all
            // the provisions, so a surplus of one (grain) never leaves no room for another (wood). Goods it
            // keeps none of stay together within their share of the capacity.
            let capacity: u32 = stores.iter().map(|&(_, c)| c).sum();
            left = left.min(match town_provisions.get(&resource) {
                Some(&keeps) => {
                    let spare = capacity.saturating_sub(town_provisions.values().sum());
                    (keeps + spare / town_provisions.len() as u32).saturating_sub(held(&stockpiles, resource))
                }
                None => {
                    let unneeded_held: u32 = stores
                        .iter()
                        .filter_map(|&(s, _)| stockpiles.get(s).ok())
                        .flat_map(|s| s.0.iter())
                        .filter(|(r, _)| !town_provisions.contains_key(r))
                        .map(|(_, &n)| n)
                        .sum();
                    ((capacity as f32 * unneeded_share) as u32).saturating_sub(unneeded_held)
                }
            });

            // Fill the storehouses in order, and take what was placed out of the building. What didn't fit
            // stays there for next time.
            for &(store, capacity) in &stores {
                let Ok(mut stockpile) = stockpiles.get_mut(store) else { continue };
                let put = stockpile.put(resource, left, capacity);
                left -= put;
                storage.take(resource, put);
                logistics.used += put;
                errands.collecting += put;
                log.write_batch(ActionMessage::of(building, [(resource, put)], |goods| Action::Delivered { to: store, goods }));
            }
        }
    }
}
