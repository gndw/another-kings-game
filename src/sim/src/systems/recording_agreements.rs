use bevy_ecs::prelude::*;

use crate::components::*;

pub fn recording_agreements(mut agreements: Query<(&AgreementAim, &mut AgreementHistory)>) {
    for (aim, mut history) in &mut agreements {
        history.push(aim.movable);
    }
}
