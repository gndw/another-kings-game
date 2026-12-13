use bevy_ecs::prelude::*;

use crate::components::*;

pub fn measuring_efficiency(
    mut buildings: Query<(&BuildingStaff, Option<&BuildingHouseholds>, &mut BuildingEfficiency)>,
    households: Query<&HouseholdEfficiency>,
) {
    for (staff, workers, mut efficiency) in &mut buildings {
        // The average of everyone who works there. Places nobody fills don't count here: they lower
        // the building's share of its staff instead.
        let each: Vec<f32> = workers.into_iter().flat_map(|w| w.iter()).filter_map(|h| households.get(h).ok()).map(|e| e.0).collect();
        efficiency.0 = match each.len() {
            0 if staff.needed == 0 => 1.0,
            0 => 0.0,
            n => each.iter().sum::<f32>() / n as f32,
        };
    }
}
