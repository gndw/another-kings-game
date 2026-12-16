use bevy_ecs::prelude::*;

use crate::components::*;

pub fn completing_shipments(mut commands: Commands, shipments: Query<(Entity, &AgreementOnce)>) {
    // A one-time shipment ends once all of it came.
    for (agreement, once) in &shipments {
        if once.delivered >= once.amount {
            commands.entity(agreement).despawn();
        }
    }
}
