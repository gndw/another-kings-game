use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;

use crate::components::*;

/// What a job pays, in a building or on a construction site.
#[derive(SystemParam)]
pub struct Wages<'w, 's> {
    buildings: Query<'w, 's, &'static BuildingOfKind>,
    sites: Query<'w, 's, &'static ConstructionOf>,
    workers: Query<'w, 's, &'static BuildingKindWorkers>,
    constructions: Query<'w, 's, &'static BuildingKindConstruction>,
}

impl Wages<'_, '_> {
    /// What a worker of a population class is paid a day for `job` (a `HouseholdJob`'s), in the smallest coin.
    pub fn of(&self, job: Entity, class: Entity) -> u64 {
        if let Ok(site) = self.sites.get(job) {
            let kind = self.buildings.get(site.0).ok();
            return kind.and_then(|k| self.constructions.get(k.0).ok()).map_or(0, |c| c.wage(class));
        }
        let kind = self.buildings.get(job).ok();
        kind.and_then(|k| self.workers.get(k.0).ok()).map_or(0, |w| w.wage(class))
    }
}
