use bevy_ecs::prelude::*;

use crate::components::*;

pub fn feeding_households(
    mut households: Query<(&HouseholdClass, &HouseholdSize, &mut HouseholdInventory, &mut HouseholdFed)>,
    populations: Query<&PopulationNeeds>,
) {
    for (class, size, mut inventory, mut fed) in &mut households {
        let Ok(needs) = populations.get(class.0) else { continue };

        // Use up the day's needs from its own inventory, as far as it holds them, and keep the
        // smallest share it had of any need. That share scales its work today.
        let mut share = 1.0f32;
        for need in needs.of(size.0) {
            let got = inventory.take(need.resource, need.amount);
            share = share.min(got as f32 / need.amount as f32);
        }
        fed.0 = share;
    }
}
