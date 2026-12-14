use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::systems::KingdomStores;
use crate::components::*;
use crate::messages::{Action, ActionMessage};

pub fn consuming_resources(
    settlements: Query<(Entity, &SettlementBuildings)>,
    mut buildings: Query<(&BuildingEnabled, &BuildingOfKind, &BuildingCount, &BuildingStaff, &mut BuildingSupplied, Option<&mut BuildingEfficiency>)>,
    kinds: Query<&BuildingKindConsumes>,
    mut stores: KingdomStores,
    mut log: MessageWriter<ActionMessage>,
) {
    for (settlement, settlement_buildings) in &settlements {
        let Some(town) = stores.town(settlement) else { continue };

        // Go through the buildings in list order, so the first ones listed come first when goods are short.
        for building in settlement_buildings.iter() {
            let Ok((enabled, of_kind, count, staff, mut supplied, efficiency)) = buildings.get_mut(building) else { continue };
            let Ok(consumes) = kinds.get(of_kind.0) else { continue };

            // Turned off or without workers it uses up nothing.
            if !enabled.0 || staff.share() == 0.0 {
                continue;
            }

            // Fetch what it consumes today from the storehouses and use it up, but leave a day of what the
            // town's households buy. Keep the smallest share it had of any need.
            let mut share = 1.0f32;
            let mut used: BTreeMap<Entity, u32> = BTreeMap::new();
            for (r, n) in daily_needs(Some(consumes), count.0) {
                let spare = stores.held(&town, r).saturating_sub(stores.household_needs(&town, r));
                let got = stores.withdraw(&town, r, n.min(spare));
                share = share.min(got as f32 / n as f32);
                *used.entry(r).or_default() += got;
            }
            supplied.0 = share;
            log.write_batch(ActionMessage::of(building, used, Action::Consumed));

            // Short of any of it, its workers get that much less done today.
            if let Some(mut efficiency) = efficiency {
                efficiency.0 *= share;
            }
        }
    }
}
