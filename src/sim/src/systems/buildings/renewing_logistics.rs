use bevy_ecs::prelude::*;

use crate::components::*;

pub fn renewing_logistics(
    mut buildings: Query<(
        &BuildingOfKind,
        &BuildingCount,
        &BuildingStaff,
        &BuildingEfficiency,
        &mut BuildingLogistics,
        Option<&BuildingCartsAway>,
    )>,
    kinds: Query<&BuildingKindLogistics>,
) {
    for (of_kind, count, staff, efficiency, mut logistics, away) in &mut buildings {
        // A carters' yard has one cart for each worker, less those on the road already. A market can sell as many
        // goods as its workers get done.
        *logistics = match away {
            Some(away) => BuildingLogistics { capacity: staff.assigned, used: away.0 },
            None => {
                let limit = kinds.get(of_kind.0).map_or(0, |l| l.0 * count.0);
                BuildingLogistics { capacity: scale(limit, staff.share() * efficiency.0), used: 0 }
            }
        };
    }
}
