use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};

pub fn feeding_buildings(
    settlements: Query<&SettlementBuildings>,
    buildings: Query<(&BuildingOfKind, &BuildingCount)>,
    kinds: Query<(&BuildingKindConsumes, &BuildingKindInternalStorage)>,
    mut administrations: Query<&mut BuildingLogistics, With<BuildingReserves>>,
    mut stockpiles: Query<&mut BuildingStockpile>,
    mut internals: Query<&mut BuildingInternalStorage>,
    mut log: MessageWriter<ActionMessage>,
) {
    for settlement_buildings in &settlements {
        // The town's storehouses, which the goods come from, and its administration, which moves them.
        let stores: Vec<Entity> = settlement_buildings.iter().filter(|&b| stockpiles.contains(b)).collect();
        let Some(administration) = settlement_buildings.iter().find(|&b| administrations.contains(b)) else { continue };
        let Ok(mut logistics) = administrations.get_mut(administration) else { continue };

        // Supply the buildings in list order, so the first ones listed come first when goods or
        // logistics are short.
        for building in settlement_buildings.iter() {
            let Ok((of_kind, count)) = buildings.get(building) else { continue };
            let Ok((consumes, kind_storage)) = kinds.get(of_kind.0) else { continue };
            let Ok(mut storage) = internals.get_mut(building) else { continue };

            // What each store gave, resource by resource.
            let mut given: Vec<Vec<(Entity, u32)>> = vec![Vec::new(); stores.len()];

            // Take what it lacks of each need from the stores in order, as far as they hold it and the
            // administration can still move goods today, and put it into the building's internal storage
            // (which always has room for a day of it).
            for (r, n) in daily_needs(Some(consumes), count.0) {
                let wanted = n.saturating_sub(storage.get(r)).min(logistics.left());
                let mut owed = wanted;
                for (i, &store) in stores.iter().enumerate() {
                    if let Ok(mut stockpile) = stockpiles.get_mut(store) {
                        let took = stockpile.take(r, owed);
                        owed -= took;
                        given[i].push((r, took));
                    }
                }
                storage.put(r, wanted - owed, kind_storage.capacity(r, count.0));
                logistics.used += wanted - owed;
            }

            // Log a delivery for each store that gave something.
            for (&store, goods) in stores.iter().zip(given) {
                log.write_batch(ActionMessage::of(store, goods, |goods| Action::Delivered { to: building, goods }));
            }
        }
    }
}
