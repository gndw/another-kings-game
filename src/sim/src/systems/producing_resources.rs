use bevy_ecs::prelude::*;

use crate::components::*;
use crate::events::BuildingProduced;
use crate::messages::{Action, ActionMessage};

/// Every active building makes its day's output (in the share of its workers it has) into its own internal storage, after
/// [`consuming_resources`](super::consuming_resources) in [`OnDay`](super::OnDay), as far
/// as there is room (what doesn't fit is lost), and triggers [`BuildingProduced`]. The
/// settlement's administration observes that and decides what to do with the goods
/// ([`administering_production`](super::administering_production)). Writes `Produced`.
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
        if *status != BuildingStatus::Active {
            continue;
        }
        let Ok((upgrades, produces, kind_storage)) = kinds.get(of_kind.0) else { continue };
        let Some(m) = upgrades.scaled(level.0, count.0) else { continue };
        let share = staff.share();
        let goods: Vec<ResourceAmount> = produces
            .0
            .iter()
            .map(|a| ResourceAmount {
                resource: a.resource,
                amount: storage.put(a.resource, scale(a.amount, m.output * share), kind_storage.capacity(a.resource, m)),
            })
            .collect();
        log.write_batch(ActionMessage::of(building, goods.iter().map(|a| (a.resource, a.amount)), Action::Produced));
        commands.trigger(BuildingProduced { entity: building, goods });
    }
}
