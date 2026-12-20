use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::systems::{KingdomStores, StockAccess};
use crate::components::*;
use crate::messages::{Action, ActionMessage};

pub fn consuming_resources(
    settlements: Query<(Entity, &SettlementBuildings)>,
    mut buildings: Query<(&BuildingEnabled, &BuildingOfKind, &BuildingCount, &BuildingStaff, &mut BuildingSupplied)>,
    kinds: Query<&BuildingKindConsumes>,
    mut stores: KingdomStores,
    access: StockAccess,
    mut log: MessageWriter<ActionMessage>,
) {
    for (settlement, settlement_buildings) in &settlements {
        let Some(town) = stores.town(settlement) else { continue };

        for building in settlement_buildings.iter() {
            let Ok((enabled, of_kind, count, staff, mut supplied)) = buildings.get_mut(building) else { continue };
            let Ok(consumes) = kinds.get(of_kind.0) else { continue };

            if !enabled.0 || staff.share() == 0.0 {
                continue;
            }

            let mut share = 1.0f32;
            let mut used: BTreeMap<Entity, u32> = BTreeMap::new();
            for (r, n) in daily_needs(Some(consumes), count.0) {
                let held = stores.held(&town, r);
                let open = access.open(settlement, r, LocalUse::Building(of_kind.0), held);
                let spare = open.min(held.saturating_sub(stores.household_needs(&town, r)));
                let got = stores.withdraw(&town, r, n.min(spare));
                share = share.min(got as f32 / n as f32);
                *used.entry(r).or_default() += got;
            }
            supplied.0 = share;
            log.write_batch(ActionMessage::of(building, used, Action::Consumed));
        }
    }
}
