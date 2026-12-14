use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;

use crate::components::*;

/// What a job in a building pays.
#[derive(SystemParam)]
pub struct Wages<'w, 's> {
    buildings: Query<'w, 's, &'static BuildingOfKind>,
    workers: Query<'w, 's, &'static BuildingKindWorkers>,
}

impl Wages<'_, '_> {
    /// What a worker of a population class is paid a day in `building`, in the smallest coin.
    pub fn of(&self, building: Entity, class: Entity) -> u64 {
        let kind = self.buildings.get(building).ok();
        kind.and_then(|k| self.workers.get(k.0).ok()).map_or(0, |w| w.wage(class))
    }
}
