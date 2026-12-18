use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;

use crate::components::*;

#[derive(SystemParam)]
pub struct Wages<'w, 's> {
    buildings: Query<'w, 's, &'static BuildingOfKind>,
    workers: Query<'w, 's, &'static BuildingKindWorkers>,
}

impl Wages<'_, '_> {
    pub fn of(&self, building: Entity, class: Entity) -> u64 {
        let kind = self.buildings.get(building).ok();
        kind.and_then(|k| self.workers.get(k.0).ok()).map_or(0, |w| w.wage(class))
    }
}
