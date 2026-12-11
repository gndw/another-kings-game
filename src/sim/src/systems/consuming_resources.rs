use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};

/// Every building uses up what it consumes today, after [`feeding_buildings`](super::feeding_buildings)
/// in [`OnDay`](super::OnDay), from its internal storage. A building with workers that holds all
/// it consumes takes it and is `Active`; one with no workers, or short of what it consumes, takes
/// nothing and is `Inactive` today. Writes `Consumed`.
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
        let Ok((upgrades, consumes)) = kinds.get(of_kind.0) else { continue };
        let Some(m) = upgrades.scaled(level.0, count.0) else { continue };
        let staffed = staff.needed == 0 || staff.assigned > 0;
        let needs = daily_needs(consumes, m);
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
        *status = if fed { BuildingStatus::Active } else { BuildingStatus::Inactive };
    }
}
