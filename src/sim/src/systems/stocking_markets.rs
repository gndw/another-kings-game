use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};

pub fn stocking_markets(
    settlements: Query<&SettlementBuildings>,
    buildings: Query<(&BuildingOfKind, &BuildingCount)>,
    kinds: Query<&BuildingKindMarketplace>,
    needs: Query<&BuildingNeeds>,
    mut yards: Query<(&mut BuildingLogistics, &mut BuildingErrands)>,
    mut stockpiles: Query<&mut BuildingStockpile>,
    mut internals: Query<&mut BuildingInternalStorage>,
    mut log: MessageWriter<ActionMessage>,
) {
    for settlement_buildings in &settlements {
        // The town's storehouses, its carts, and what its households use a day.
        let stores: Vec<Entity> = settlement_buildings.iter().filter(|&b| stockpiles.contains(b)).collect();
        let Some(yard) = settlement_buildings.iter().find(|&b| yards.contains(b)) else { continue };
        let Ok((mut logistics, mut errands)) = yards.get_mut(yard) else { continue };
        let Some(needs) = settlement_buildings.iter().find_map(|b| needs.get(b).ok()) else { continue };

        for market in settlement_buildings.iter() {
            let Ok((of_kind, count)) = buildings.get(market) else { continue };
            let Ok(kind) = kinds.get(of_kind.0) else { continue };
            let Ok(mut shelves) = internals.get_mut(market) else { continue };

            // What each store gave, resource by resource.
            let mut given: Vec<Vec<(Entity, u32)>> = vec![Vec::new(); stores.len()];

            // Fill up the shelves from the stores, in order, as far as they hold the goods and the carts
            // get. When the carts can't bring it all, every good gets the same share of what it lacks.
            let lacks: Vec<(Entity, u32, u32)> =
                kind.shelves_for(count.0, &needs.households).into_iter().map(|(r, full)| (r, full, full.saturating_sub(shelves.get(r)))).collect();
            let all: u32 = lacks.iter().map(|&(_, _, n)| n).sum();
            let share = (logistics.left() as f32 / all.max(1) as f32).min(1.0);
            for (resource, full, lacking) in lacks {
                let wanted = scale(lacking, share).min(logistics.left());
                let mut owed = wanted;
                for (i, &store) in stores.iter().enumerate() {
                    if let Ok(mut stockpile) = stockpiles.get_mut(store) {
                        let took = stockpile.take(resource, owed);
                        owed -= took;
                        given[i].push((resource, took));
                    }
                }
                shelves.put(resource, wanted - owed, full);
                logistics.used += wanted - owed;
                errands.market += wanted - owed;
            }

            // Log a delivery for each store that gave something.
            for (&store, goods) in stores.iter().zip(given) {
                log.write_batch(ActionMessage::of(store, goods, |goods| Action::Delivered { to: market, goods }));
            }
        }
    }
}
