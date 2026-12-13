use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};

pub fn raising_buildings(
    mut commands: Commands,
    mut sites: Query<(Entity, &ConstructionOf, &mut ConstructionWork, Option<&BuildingHouseholds>)>,
    mut buildings: Query<(&BuildingOfKind, &mut BuildingCount)>,
    kinds: Query<&BuildingKindConstruction>,
    households: Query<&HouseholdEfficiency>,
    mut log: MessageWriter<ActionMessage>,
) {
    let mut built: BTreeMap<Entity, u32> = BTreeMap::new();
    for (site, of, mut work, builders) in &mut sites {
        let Ok((of_kind, mut count)) = buildings.get_mut(of.0) else { continue };
        let Ok(construction) = kinds.get(of_kind.0) else { continue };

        // Add today's work: the share of its builders it has, times how well they work.
        let each: f32 = builders.into_iter().flat_map(|b| b.iter()).filter_map(|h| households.get(h).ok()).map(|e| e.0).sum();
        work.today = each / construction.builders().max(1) as f32;
        work.done += work.today;

        // Once all of it is done there is one more building. Its builders are free again, and the first to
        // be asked to work in it tomorrow (`staffing_buildings`).
        if work.left(construction.days) == 0.0 {
            count.0 += 1;
            commands.entity(site).despawn();
            *built.entry(of.0).or_default() += 1;
        }
    }

    // Log what was finished.
    for (building, count) in built {
        log.write(ActionMessage { building, action: Action::Built { count } });
    }
}
