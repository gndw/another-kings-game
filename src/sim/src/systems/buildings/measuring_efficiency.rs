use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;

pub fn measuring_efficiency(
    mut buildings: Query<(&BuildingEnabled, &BuildingStaff, Option<&BuildingHouseholds>, &mut BuildingEfficiency)>,
    households: Query<(&HouseholdClass, &HouseholdHealth)>,
) {
    for (enabled, staff, workers, mut efficiency) in &mut buildings {
        // Turned off, it gets nothing done, whoever works there.
        if !enabled.0 {
            efficiency.0 = 0.0;
            continue;
        }

        // The health of everyone who works there, by class. Places nobody fills don't count here: they lower
        // the building's share of its staff instead.
        let mut groups: BTreeMap<Entity, Vec<f32>> = BTreeMap::new();
        for (class, health) in workers.into_iter().flat_map(|w| w.iter()).filter_map(|h| households.get(h).ok()) {
            groups.entry(class.0).or_default().push(health.0);
        }

        // Each class does its own part of the work, so their average healths are multiplied: unhealthy
        // clerks hold back the peasants whose paperwork they do.
        efficiency.0 = match groups.len() {
            0 if staff.needed == 0 => 1.0,
            0 => 0.0,
            _ => groups.values().map(|each| each.iter().sum::<f32>() / each.len() as f32).product(),
        };
    }
}
