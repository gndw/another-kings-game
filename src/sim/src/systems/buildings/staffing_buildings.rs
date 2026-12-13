use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};

pub fn staffing_buildings(
    mut commands: Commands,
    settlements: Query<(&SettlementBuildings, Option<&SettlementHouseholds>)>,
    mut buildings: Query<(&BuildingOfKind, &BuildingCount, Option<&BuildingHouseholds>, &mut BuildingStaff, Option<&mut BuildingExtraJobs>)>,
    kinds: Query<Option<&BuildingKindWorkers>>,
    constructions: Query<(&BuildingOfKind, &BuildingConstructions)>,
    sites: Query<(&ConstructionLacks, Option<&BuildingHouseholds>)>,
    requirements: Query<&BuildingKindConstruction>,
    classes: Query<&HouseholdClass>,
    jobless: Query<&HouseholdClass, Without<HouseholdJob>>,
    mut log: MessageWriter<ActionMessage>,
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
            let Ok((of_kind, count, working, mut staff, _)) = buildings.get_mut(building) else { continue };
            let Ok(workers) = kinds.get(of_kind.0) else { continue };

            // Those who work there keep their job; free households take the places left. Anyone beyond its
            // regular places is there for an extra job.
            let mut assigned = 0;
            let mut needed = 0;
            for (class, n) in workers_needed(workers, count.0) {
                let kept = working.map_or(0, |w| w.iter().filter(|&h| classes.get(h).is_ok_and(|c| c.0 == class)).count() as u32);
                let free = free.entry(class).or_default();
                let hired = (n.saturating_sub(kept) as usize).min(free.len());
                for household in free.drain(..hired) {
                    commands.entity(household).insert(HouseholdJob(building));
                }
                assigned += n.min(kept + hired as u32);
                needed += n;
            }

            // Note how many it has, out of how many it needs.
            *staff = BuildingStaff { assigned, needed };
        }

        // Then those still free go and build, where the materials are there, until the building is done: the
        // first ordered gets all its builders first.
        for building in settlement_buildings.iter() {
            let Ok((of_kind, of_building)) = constructions.get(building) else { continue };
            let Ok(construction) = requirements.get(of_kind.0) else { continue };
            for site in of_building.iter() {
                let Ok((lacks, builders)) = sites.get(site) else { continue };
                if !lacks.0.is_empty() {
                    continue;
                }
                for group in &construction.workers {
                    let there = builders.map_or(0, |b| b.iter().filter(|&h| classes.get(h).is_ok_and(|c| c.0 == group.population)).count());
                    let free = free.entry(group.population).or_default();
                    let hired = (group.count as usize).saturating_sub(there).min(free.len());
                    for household in free.drain(..hired) {
                        commands.entity(household).insert(HouseholdJob(site));
                    }
                }
            }
        }

        // Then those still free take the extra jobs there are for a while (`opening_extra_jobs`), and those
        // no longer needed go, the last to come first.
        for building in settlement_buildings.iter() {
            let Ok((of_kind, count, working, _, Some(mut extra))) = buildings.get_mut(building) else { continue };
            let Ok(workers) = kinds.get(of_kind.0) else { continue };
            let before = extra.filled;
            let mut open = extra.open;
            extra.filled = 0;
            for (class, n) in workers_needed(workers, count.0) {
                let there: Vec<Entity> =
                    working.into_iter().flat_map(|w| w.iter()).filter(|&h| classes.get(h).is_ok_and(|c| c.0 == class)).collect();
                let temporary = there.get(n as usize..).unwrap_or_default();
                let stay = temporary.len().min(open as usize);
                for &household in &temporary[stay..] {
                    commands.entity(household).remove::<HouseholdJob>();
                }
                let free = free.entry(class).or_default();
                let hired = (open as usize - stay).min(free.len());
                for household in free.drain(..hired) {
                    commands.entity(household).insert(HouseholdJob(building));
                }
                extra.filled += (stay + hired) as u32;
                open -= (stay + hired) as u32;
            }

            // Log who came or went.
            if extra.filled > before {
                log.write(ActionMessage { building, action: Action::Hired { workers: extra.filled - before } });
            } else if extra.filled < before {
                log.write(ActionMessage { building, action: Action::LetGo { workers: before - extra.filled } });
            }
        }
    }
}
