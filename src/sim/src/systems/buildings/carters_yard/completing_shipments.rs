use bevy_ecs::prelude::*;

use crate::components::*;

pub fn completing_shipments(mut commands: Commands, shipments: Query<(Entity, &AgreementOnce)>) {
    for (agreement, once) in &shipments {
        if once.delivered >= once.amount {
            commands.entity(agreement).despawn();
        }
    }
}
