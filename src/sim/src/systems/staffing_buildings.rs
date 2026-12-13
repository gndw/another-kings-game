use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;

pub fn staffing_buildings(
    mut commands: Commands,
    settlements: Query<(&SettlementBuildings, Option<&SettlementHouseholds>)>,
    mut buildings: Query<(&BuildingOfKind, &BuildingCount, Option<&BuildingHouseholds>, &mut BuildingStaff)>,
    kinds: Query<Option<&BuildingKindWorkers>>,
    classes: Query<&HouseholdClass>,
    jobless: Query<&HouseholdClass, Without<HouseholdJob>>,
    populations: Query<&PopulationLifestyles>,
    mut lifestyles: Query<&mut HouseholdLifestyle>,
) {
    for (settlement_buildings, households) in &settlements {
        // The households looking for work today, by class.
        let mut free: BTreeMap<Entity, Vec<Entity>> = BTreeMap::new();
        for household in households.into_iter().flat_map(|h| h.iter()) {
            if let Ok(class) = jobless.get(household) {
                free.entry(class.0).or_default().push(household);
            }
        }

        // Go through the buildings in list order, so the first ones listed get workers first.
        for building in settlement_buildings.iter() {
            let Ok((of_kind, count, working, mut staff)) = buildings.get_mut(building) else { continue };
            let Ok(workers) = kinds.get(of_kind.0) else { continue };

            // Those who work there keep their job; free households take the places left, and with them the
            // lifestyle of their class with a job.
            let mut assigned = 0;
            let mut needed = 0;
            for (class, n) in workers_needed(workers, count.0) {
                let kept = working.map_or(0, |w| w.iter().filter(|&h| classes.get(h).is_ok_and(|c| c.0 == class)).count() as u32);
                let free = free.entry(class).or_default();
                let hired = (n.saturating_sub(kept) as usize).min(free.len());
                for household in free.drain(..hired) {
                    commands.entity(household).insert(HouseholdJob(building));
                    if let (Ok(of_class), Ok(mut lifestyle)) = (populations.get(class), lifestyles.get_mut(household)) {
                        lifestyle.0 = of_class.with_job;
                    }
                }
                assigned += kept + hired as u32;
                needed += n;
            }

            // Note how many it has, out of how many it needs.
            *staff = BuildingStaff { assigned, needed };
        }

        // Those still without a job live as their class does without one.
        for (class, households) in free {
            let Ok(of_class) = populations.get(class) else { continue };
            for household in households {
                if let Ok(mut lifestyle) = lifestyles.get_mut(household) {
                    lifestyle.0 = of_class.without_job;
                }
            }
        }
    }
}
