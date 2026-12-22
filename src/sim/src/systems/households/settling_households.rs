use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage, Moved};

pub fn settling_households(
    mut commands: Commands,
    mut log: MessageWriter<ActionMessage>,
    mut moving: Query<(Entity, &HouseholdClass, &HouseholdSize, &mut HouseholdMoving, &mut HouseholdJobless)>,
    mut towns: Query<&mut SettlementMigration>,
) {
    let mut arrived: BTreeMap<(Entity, Entity, Entity, HouseholdMoveReason), (u32, u32)> = BTreeMap::new();
    for (household, class, size, mut trip, mut jobless) in &mut moving {
        trip.days_left = trip.days_left.saturating_sub(1);
        if trip.days_left > 0 {
            continue;
        }
        jobless.0 = 0;
        commands.entity(household).remove::<HouseholdMoving>().insert(HouseholdSettlement(trip.to));
        let group = arrived.entry((trip.to, trip.from, class.0, trip.reason)).or_default();
        group.0 += 1;
        group.1 += size.0;
    }

    for ((to, from, class, reason), (households, people)) in arrived {
        log.write(ActionMessage { building: to, action: Action::Arrived { from, moved: Moved { class, reason, households, people } } });
        if let Ok(mut migration) = towns.get_mut(to) {
            migration.today.push(MigrationMove { town: from, class, reason, arrived: true, households, people });
        }
    }
}
