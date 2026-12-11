use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};

/// Every building eats its month's needs, after [`feeding_buildings`](super::feeding_buildings)
/// in [`OnMonth`](super::OnMonth): its own `consumes` plus its workers' needs, from its internal
/// storage. If it holds all of them it takes them and is `Active`; if not it takes nothing and is
/// `Inactive` for the month. A building that needs nothing is always `Active`. Writes `Consumed`.
pub fn consuming_resources(
    mut log: MessageWriter<ActionMessage>,
    mut buildings: Query<(Entity, &BuildingOfKind, &BuildingLevel, &mut BuildingStatus, Option<&mut BuildingInternalStorage>)>,
    kinds: Query<(&BuildingKindUpgrades, Option<&BuildingKindConsumes>, Option<&BuildingKindWorkers>)>,
    populations: Query<&PopulationNeeds>,
) {
    let needs_of = |p: Entity| populations.get(p).ok().map(|n| n.0.as_slice());
    for (building, of_kind, level, mut status, storage) in &mut buildings {
        let Ok((upgrades, consumes, workers)) = kinds.get(of_kind.0) else { continue };
        let Some(m) = upgrades.multipliers(level.0) else { continue };
        let needs = monthly_needs(consumes, workers, m, needs_of);
        let fed = match storage {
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
