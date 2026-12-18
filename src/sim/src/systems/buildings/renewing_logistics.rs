use bevy_ecs::prelude::*;

use crate::components::*;

pub fn renewing_logistics(
    mut buildings: Query<(
        &BuildingOfKind,
        &BuildingCount,
        &BuildingStaff,
        &mut BuildingLogistics,
    )>,
    kinds: Query<&BuildingKindLogistics>,
) {
    for (of_kind, count, staff, mut logistics) in &mut buildings {
        let limit = kinds.get(of_kind.0).map_or(0, |l| l.0 * count.0);
        *logistics = BuildingLogistics { capacity: scale(limit, staff.share()), used: 0 };
    }
}
