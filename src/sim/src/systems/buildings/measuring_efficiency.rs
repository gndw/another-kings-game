use bevy_ecs::prelude::*;

use crate::components::*;

pub fn measuring_efficiency(
    mut buildings: Query<(&BuildingEnabled, &BuildingStaff, Option<&BuildingHouseholds>, &mut BuildingEfficiency)>,
    households: Query<&HouseholdHealth>,
) {
    for (enabled, staff, workers, mut efficiency) in &mut buildings {
        // Turned off, it gets nothing done, whoever works there.
        if !enabled.0 {
            efficiency.0 = 0.0;
            continue;
        }

        // The average health of everyone who works there. Places nobody fills don't count here: they lower
        // the building's share of its staff instead.
        let each: Vec<f32> = workers.into_iter().flat_map(|w| w.iter()).filter_map(|h| households.get(h).ok()).map(|e| e.0).collect();
        efficiency.0 = match each.len() {
            0 if staff.needed == 0 => 1.0,
            0 => 0.0,
            n => each.iter().sum::<f32>() / n as f32,
        };
    }
}
