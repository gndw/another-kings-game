use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;

pub fn staffing_buildings(
    settlements: Query<(&SettlementBuildings, &SettlementPopulation)>,
    mut buildings: Query<(&BuildingOfKind, &BuildingCount, Option<&BuildingCrop>, &mut BuildingStaff)>,
    kinds: Query<Option<&BuildingKindWorkers>>,
    workforce: Query<&PopulationWorkforce>,
) {
    for (settlement_buildings, population) in &settlements {
        // Who can work today, by class: the class's workforce share.
        let mut free: BTreeMap<Entity, u32> = population
            .0
            .iter()
            .map(|g| {
                let share = workforce.get(g.population).map_or(0.0, |w| w.0);
                (g.population, (g.count as f32 * share).floor() as u32)
            })
            .collect();

        // Fill the jobs in list order, so the first buildings listed get workers first.
        for building in settlement_buildings.iter() {
            let Ok((of_kind, count, crop, mut staff)) = buildings.get_mut(building) else { continue };
            let Ok(workers) = kinds.get(of_kind.0) else { continue };

            // A seasonal building with nothing growing needs nobody: its workers are free.
            let workers = workers.filter(|_| crop.is_none_or(|c| c.0.is_some()));

            // Give the building as many of the workers it needs as are still free.
            let mut assigned = 0;
            let mut needed = 0;
            for (class, n) in workers_needed(workers, count.0) {
                let available = free.entry(class).or_default();
                let take = n.min(*available);
                *available -= take;
                assigned += take;
                needed += n;
            }

            // Note how many it got, out of how many it needs.
            *staff = BuildingStaff { assigned, needed };
        }
    }
}
