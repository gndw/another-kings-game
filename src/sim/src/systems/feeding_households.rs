use bevy_ecs::prelude::*;

use crate::components::*;

pub fn feeding_households(
    mut households: Query<(
        &HouseholdClass,
        &HouseholdLifestyle,
        &HouseholdSize,
        &mut HouseholdInventory,
        &mut HouseholdFed,
        &mut HouseholdEfficiency,
    )>,
    populations: Query<&PopulationLifestyles>,
    lifestyles: Query<(&LifestyleNeeds, &LifestyleEfficiency)>,
) {
    for (class, lifestyle, size, mut inventory, mut fed, mut efficiency) in &mut households {
        let Ok((needs, full)) = lifestyles.get(lifestyle.0) else { continue };

        // Use up the day's needs from its own inventory, as far as it holds them, and keep the
        // smallest share it had of any need.
        let mut share = 1.0f32;
        for need in needs.of(size.0) {
            let got = inventory.take(need.resource, need.amount);
            share = share.min(got as f32 / need.amount as f32);
        }
        fed.0 = share;

        // Its worker works as well as its lifestyle allows. The less it had, the closer that falls to
        // that of its class's worst lifestyle.
        let least = populations
            .get(class.0)
            .ok()
            .and_then(|p| lifestyles.get(p.worst()?).ok())
            .map_or(0.0, |(_, worst)| worst.0.min(full.0));
        efficiency.0 = least + (full.0 - least) * share;
    }
}
