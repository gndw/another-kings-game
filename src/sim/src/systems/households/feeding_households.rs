use bevy_ecs::prelude::*;

use crate::components::*;

pub fn feeding_households(
    mut households: Query<(
        &HouseholdClass,
        &HouseholdLifestyle,
        &HouseholdSize,
        &mut HouseholdInventory,
        &mut HouseholdFed,
        &mut HouseholdHappiness,
    )>,
    populations: Query<(&PopulationLifestyles, &PopulationHappinessDays)>,
    lifestyles: Query<(&LifestyleNeeds, &LifestyleHappiness)>,
) {
    for (class, lifestyle, size, mut inventory, mut fed, mut happiness) in &mut households {
        let Ok((needs, full)) = lifestyles.get(lifestyle.0) else { continue };
        let Ok((ways, days)) = populations.get(class.0) else { continue };

        let mut share = 1.0f32;
        for need in needs.of(size.0) {
            let got = inventory.take(need.resource, need.amount);
            share = share.min(got as f32 / need.amount as f32);
        }
        fed.0 = share;

        let least = ways.worst().and_then(|w| lifestyles.get(w).ok()).map_or(0.0, |(_, worst)| worst.0.min(full.0));
        let today = least + (full.0 - least) * share;

        let days = if today < happiness.0 { days.decline } else { days.recovery };
        happiness.0 += (today - happiness.0) / days as f32;
    }
}
