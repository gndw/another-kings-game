use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};

pub fn consuming_resources(
    mut log: MessageWriter<ActionMessage>,
    mut buildings: Query<(
        Entity,
        &BuildingOfKind,
        &BuildingLevel,
        &BuildingCount,
        &BuildingStaff,
        &mut BuildingStatus,
        Option<&mut BuildingInternalStorage>,
    )>,
    kinds: Query<(&BuildingKindUpgrades, Option<&BuildingKindConsumes>)>,
) {
    for (building, of_kind, level, count, staff, mut status, storage) in &mut buildings {
        // What the building consumes today, at its level and count, and whether anyone works it.
        let Ok((upgrades, consumes)) = kinds.get(of_kind.0) else { continue };
        let Some(m) = upgrades.scaled(level.0, count.0) else { continue };
        let staffed = staff.needed == 0 || staff.assigned > 0;
        let needs = daily_needs(consumes, m);

        // Use it up from the internal storage: all of it, or nothing if unstaffed or short.
        // A building that consumes nothing only needs workers.
        let fed = match storage {
            _ if !staffed => false,
            _ if needs.is_empty() => true,
            Some(mut storage) if storage.holds(&needs) => {
                for &(r, n) in &needs {
                    storage.take(r, n);
                }
                log.write_batch(ActionMessage::of(building, needs.iter().copied(), Action::Consumed));
                true
            }
            _ => false,
        };

        // Only a building that got what it needs works today.
        *status = if fed { BuildingStatus::Active } else { BuildingStatus::Inactive };
    }
}
