use bevy_ecs::prelude::*;

use crate::components::*;
use crate::events::BuildingProduced;
use crate::messages::{Action, ActionMessage};

pub fn producing_resources(
    mut commands: Commands,
    mut log: MessageWriter<ActionMessage>,
    mut buildings: Query<(
        Entity,
        &BuildingOfKind,
        &BuildingLevel,
        &BuildingCount,
        &BuildingStaff,
        &BuildingStatus,
        &mut BuildingInternalStorage,
    )>,
    kinds: Query<(&BuildingKindUpgrades, &BuildingKindProduces, &BuildingKindInternalStorage)>,
) {
    for (building, of_kind, level, count, staff, status, mut storage) in &mut buildings {
        // Only buildings that work today produce.
        if *status != BuildingStatus::Active {
            continue;
        }
        let Ok((upgrades, produces, kind_storage)) = kinds.get(of_kind.0) else { continue };
        let Some(m) = upgrades.scaled(level.0, count.0) else { continue };

        // Make the day's output, in the share of its workers it has, into the internal storage.
        // What doesn't fit is lost.
        let share = staff.share();
        let goods: Vec<ResourceAmount> = produces
            .0
            .iter()
            .map(|a| ResourceAmount {
                resource: a.resource,
                amount: storage.put(a.resource, scale(a.amount, m.output * share), kind_storage.capacity(a.resource, m)),
            })
            .collect();

        // Log it, and tell the town administration (`administering_production`) to collect it.
        log.write_batch(ActionMessage::of(building, goods.iter().map(|a| (a.resource, a.amount)), Action::Produced));
        commands.trigger(BuildingProduced { entity: building, goods });
    }
}
