use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};

/// Everyone eats, first in [`OnDay`](super::OnDay): each settlement's people take what their
/// classes need a day (`PopulationNeeds` times how many there are) from the storehouses, the
/// first stores first, as far as they hold it. How well they ate, the smallest share they got of
/// any need, goes into `SettlementFed`, which scales today's workforce. Writes `Eaten` on the
/// town administration.
pub fn feeding_population(
    mut settlements: Query<(&SettlementBuildings, &SettlementPopulation, &mut SettlementFed)>,
    buildings: Query<&BuildingOfKind>,
    administrations: Query<(), With<BuildingKindAdministration>>,
    populations: Query<&PopulationNeeds>,
    mut stockpiles: Query<&mut BuildingStockpile>,
    mut log: MessageWriter<ActionMessage>,
) {
    for (settlement_buildings, population, mut fed) in &mut settlements {
        let mut needs: BTreeMap<Entity, u32> = BTreeMap::new();
        for group in &population.0 {
            for need in populations.get(group.population).map(|n| n.0.as_slice()).unwrap_or_default() {
                *needs.entry(need.resource).or_default() += need.amount * group.count;
            }
        }
        let stores: Vec<Entity> = settlement_buildings.iter().filter(|&b| stockpiles.contains(b)).collect();
        let mut share = 1.0f32;
        let mut eaten = Vec::new();
        for (&r, &n) in &needs {
            let mut owed = n;
            for &store in &stores {
                if let Ok(mut stockpile) = stockpiles.get_mut(store) {
                    owed -= stockpile.take(r, owed);
                }
            }
            eaten.push((r, n - owed));
            share = share.min((n - owed) as f32 / n as f32);
        }
        fed.0 = share;
        let administration = settlement_buildings
            .iter()
            .find(|&b| buildings.get(b).is_ok_and(|k| administrations.contains(k.0)));
        if let Some(administration) = administration {
            log.write_batch(ActionMessage::of(administration, eaten, Action::Eaten));
        }
    }
}
