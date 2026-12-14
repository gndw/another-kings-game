use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::systems::KingdomStores;
use crate::components::*;
use crate::messages::{Action, ActionMessage};

pub fn supplying_sites(
    settlements: Query<(Entity, &SettlementBuildings)>,
    constructions: Query<&BuildingConstructions>,
    mut sites: Query<&mut ConstructionLacks>,
    buildings: Query<(&BuildingOfKind, &BuildingNeeds)>,
    kinds: Query<&BuildingKindReserveDays>,
    mut stores: KingdomStores,
    mut log: MessageWriter<ActionMessage>,
) {
    for (settlement, settlement_buildings) in &settlements {
        // What the town needs a day, and for how many days it keeps that back, so that nobody freezes for a new
        // building. The steward sends for what the storehouses can't spare (`assessing_demands`).
        let Some(town) = stores.town(settlement) else { continue };
        let Ok((of_kind, needs)) = buildings.get(town.keeper) else { continue };
        let days = kinds.get(of_kind.0).map_or(0, |d| d.0);
        let needs = needs.total();

        for building in settlement_buildings.iter() {
            let Ok(of_building) = constructions.get(building) else { continue };

            // Bring each site what it still lacks, the first ordered first, as far as the storehouses can spare it.
            let mut given: BTreeMap<Entity, u32> = BTreeMap::new();
            for site in of_building.iter() {
                let Ok(mut lacks) = sites.get_mut(site) else { continue };
                for (&r, lacking) in lacks.0.iter_mut() {
                    let keeps = needs.get(&r).map_or(0, |n| n * days);
                    let spare = stores.held(&town, r).saturating_sub(keeps);
                    let took = stores.withdraw(&town, r, (*lacking).min(spare));
                    *lacking -= took;
                    *given.entry(r).or_default() += took;
                }
                lacks.0.retain(|_, n| *n > 0);
            }
            log.write_batch(ActionMessage::of(town.keeper, given, |goods| Action::Supplied { to: building, goods }));
        }
    }
}
