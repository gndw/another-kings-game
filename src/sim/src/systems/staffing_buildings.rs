use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;

/// The settlement's workforce goes to work, after [`feeding_population`](super::feeding_population)
/// in [`OnDay`](super::OnDay): of each population class, its `PopulationWorkforce` share can
/// work, scaled by how well the settlement ate today (`SettlementFed`). They fill the buildings'
/// jobs in the settlement's list order (so list the buildings that matter most first): each
/// building gets as many of the workers it needs as are left (`BuildingStaff`).
pub fn staffing_buildings(
    settlements: Query<(&SettlementBuildings, &SettlementPopulation, &SettlementFed)>,
    mut buildings: Query<(&BuildingOfKind, &BuildingLevel, &BuildingCount, &mut BuildingStaff)>,
    kinds: Query<(&BuildingKindUpgrades, Option<&BuildingKindWorkers>)>,
    workforce: Query<&PopulationWorkforce>,
) {
    for (settlement_buildings, population, fed) in &settlements {
        // Who can work today, by class.
        let mut free: BTreeMap<Entity, u32> = population
            .0
            .iter()
            .map(|g| {
                let share = workforce.get(g.population).map_or(0.0, |w| w.0);
                (g.population, (g.count as f32 * share * fed.0).floor() as u32)
            })
            .collect();
        for building in settlement_buildings.iter() {
            let Ok((of_kind, level, count, mut staff)) = buildings.get_mut(building) else { continue };
            let Ok((upgrades, workers)) = kinds.get(of_kind.0) else { continue };
            let Some(m) = upgrades.scaled(level.0, count.0) else { continue };
            let mut assigned = 0;
            let mut needed = 0;
            for (class, n) in workers_needed(workers, m) {
                let available = free.entry(class).or_default();
                let take = n.min(*available);
                *available -= take;
                assigned += take;
                needed += n;
            }
            *staff = BuildingStaff { assigned, needed };
        }
    }
}
