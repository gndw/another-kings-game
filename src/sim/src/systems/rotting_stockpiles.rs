use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::Calendar;

/// Goods nobody looks after rot this many times as fast as in storehouses with all their workers at
/// efficiency 1, and never faster.
const WORST_ROT: f32 = 5.0;

pub fn rotting_stockpiles(
    calendar: Res<Calendar>,
    rots: Query<(Entity, &ResourceRot)>,
    mut stores: Query<(Entity, &BuildingStaff, &BuildingEfficiency, &mut BuildingStockpile, &mut BuildingRot)>,
    mut log: MessageWriter<ActionMessage>,
) {
    for (building, staff, efficiency, mut stockpile, mut rot) in &mut stores {
        // The fewer and the poorer its workers, the faster goods rot.
        let times = rot_speed(staff.share() * efficiency.0);

        // Lose a day's part of the yearly share. What is less than one whole good is kept for tomorrow, so
        // small stocks rot too.
        let mut lost = Vec::new();
        for (resource, yearly) in &rots {
            let today = stockpile.get(resource) as f32 * yearly.0 / calendar.year_days() as f32 * times;
            let owed = rot.0.entry(resource).or_default();
            *owed += today;
            let whole = owed.floor();
            *owed -= whole;
            lost.push((resource, stockpile.take(resource, whole as u32)));
        }
        log.write_batch(ActionMessage::of(building, lost, Action::Rotted));
    }
}

/// How many times as fast goods rot in storehouses that get this share of a full day's `work` done.
pub fn rot_speed(work: f32) -> f32 {
    1.0 / work.max(1.0 / WORST_ROT)
}
