use bevy_ecs::prelude::*;

use crate::components::*;
use crate::resources::Calendar;

pub fn recording_migration(calendar: Res<Calendar>, mut towns: Query<&mut SettlementMigration>) {
    let limit = calendar.year_days() as usize;
    for mut migration in &mut towns {
        let today = std::mem::take(&mut migration.today);
        migration.days.push_back(today);
        while migration.days.len() > limit {
            migration.days.pop_front();
        }
    }
}
