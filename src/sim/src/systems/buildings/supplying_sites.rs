use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};

pub fn supplying_sites(
    settlements: Query<&SettlementBuildings>,
    constructions: Query<&BuildingConstructions>,
    mut sites: Query<&mut ConstructionLacks>,
    mut yards: Query<(&mut BuildingLogistics, &mut BuildingErrands)>,
    buildings: Query<(&BuildingOfKind, &BuildingNeeds)>,
    kinds: Query<&BuildingKindReserveDays>,
    mut stockpiles: Query<&mut BuildingStockpile>,
    mut log: MessageWriter<ActionMessage>,
) {
    for settlement_buildings in &settlements {
        // The town's storehouses, which the materials come from, and its carts, which move them.
        let stores: Vec<Entity> = settlement_buildings.iter().filter(|&b| stockpiles.contains(b)).collect();
        let Some(yard) = settlement_buildings.iter().find(|&b| yards.contains(b)) else { continue };
        let Ok((mut logistics, mut errands)) = yards.get_mut(yard) else { continue };

        // What the stores can spare: what they hold beyond the town's own needs for its reserve days, so that
        // nobody freezes for a new building. The steward sends for the rest (`assessing_demands`).
        let mut spare: BTreeMap<Entity, u32> = BTreeMap::new();
        for stockpile in stores.iter().filter_map(|&s| stockpiles.get(s).ok()) {
            for (&r, &n) in &stockpile.0 {
                *spare.entry(r).or_default() += n;
            }
        }
        let keeper = settlement_buildings.iter().find_map(|b| buildings.get(b).ok());
        if let Some((needs, days)) = keeper.and_then(|(kind, needs)| Some((needs, kinds.get(kind.0).ok()?))) {
            for (r, n) in needs.total() {
                spare.entry(r).and_modify(|s| *s = s.saturating_sub(n * days.0));
            }
        }

        for building in settlement_buildings.iter() {
            let Ok(of_building) = constructions.get(building) else { continue };

            // Bring each site what it still lacks, the first ordered first, as far as the stores can spare it
            // and the carts get today.
            let mut given: Vec<Vec<(Entity, u32)>> = vec![Vec::new(); stores.len()];
            for site in of_building.iter() {
                let Ok(mut lacks) = sites.get_mut(site) else { continue };
                for (&r, lacking) in lacks.0.iter_mut() {
                    let Some(spare) = spare.get_mut(&r) else { continue };
                    for (i, &store) in stores.iter().enumerate() {
                        let Ok(mut stockpile) = stockpiles.get_mut(store) else { continue };
                        let took = stockpile.take(r, (*lacking).min(*spare).min(logistics.left()));
                        *spare -= took;
                        *lacking -= took;
                        logistics.used += took;
                        errands.supplies += took;
                        match given[i].iter_mut().find(|(g, _)| *g == r) {
                            Some((_, n)) => *n += took,
                            None => given[i].push((r, took)),
                        }
                    }
                }
                lacks.0.retain(|_, n| *n > 0);
            }

            // Log a delivery for each store that gave something.
            for (&store, goods) in stores.iter().zip(given) {
                log.write_batch(ActionMessage::of(store, goods, |goods| Action::Supplied { to: building, goods }));
            }
        }
    }
}
