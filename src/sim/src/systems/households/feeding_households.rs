use bevy_ecs::prelude::*;

use crate::components::*;

pub fn feeding_households(
    mut households: Query<(
        &HouseholdClass,
        &HouseholdLifestyle,
        &HouseholdSize,
        &mut HouseholdInventory,
        &mut HouseholdFed,
        &mut HouseholdHealth,
    )>,
    populations: Query<(&PopulationLifestyles, &PopulationHealthDays)>,
    lifestyles: Query<(&LifestyleNeeds, &LifestyleEfficiency)>,
) {
    for (class, lifestyle, size, mut inventory, mut fed, mut health) in &mut households {
        let Ok((needs, full)) = lifestyles.get(lifestyle.0) else { continue };
        let Ok((ways, days)) = populations.get(class.0) else { continue };

        // Use up the day's needs from its own inventory, as far as it holds them, and keep the
        // smallest share it had of any need.
        let mut share = 1.0f32;
        for need in needs.of(size.0) {
            let got = inventory.take(need.resource, need.amount);
            share = share.min(got as f32 / need.amount as f32);
        }
        fed.0 = share;

        // What today allows its worker: its lifestyle's efficiency, and the less it had, the closer
        // to that of its class's worst lifestyle.
        let least = ways.worst().and_then(|w| lifestyles.get(w).ok()).map_or(0.0, |(_, worst)| worst.0.min(full.0));
        let today = least + (full.0 - least) * share;

        // Its health moves only a part of the way there each day: it falls faster than it recovers.
        let days = if today < health.0 { days.decline } else { days.recovery };
        health.0 += (today - health.0) / days as f32;
    }
}
