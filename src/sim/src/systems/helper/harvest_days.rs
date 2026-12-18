use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;

use crate::components::*;
use crate::resources::{Calendar, GameDate};

#[derive(SystemParam)]
pub struct HarvestDays<'w, 's> {
    date: Res<'w, GameDate>,
    calendar: Res<'w, Calendar>,
    seasonal: Query<'w, 's, (&'static BuildingKindProduces, &'static BuildingKindSeason)>,
}

impl HarvestDays<'_, '_> {
    pub fn until(&self) -> (BTreeMap<Entity, u32>, BTreeMap<Entity, u32>) {
        let mut until_harvest: BTreeMap<Entity, u32> = BTreeMap::new();
        let mut until_next_harvest: BTreeMap<Entity, u32> = BTreeMap::new();
        for (produces, season) in &self.seasonal {
            let until_next = self.calendar.days_until(self.date.year_day(), season.harvest);
            let since_last = self.calendar.days_until(season.harvest, season.harvest) - until_next;
            let days = match season.harvest_days.saturating_sub(since_last + 1) {
                0 => until_next,
                still_to_come => still_to_come,
            };
            for a in &produces.0 {
                until_harvest.entry(a.resource).and_modify(|d| *d = days.min(*d)).or_insert(days);
                until_next_harvest.entry(a.resource).and_modify(|d| *d = until_next.min(*d)).or_insert(until_next);
            }
        }
        (until_harvest, until_next_harvest)
    }
}
