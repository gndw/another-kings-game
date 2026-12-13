use bevy_ecs::prelude::*;

use crate::components::*;

pub fn renewing_logistics(
    mut buildings: Query<(&BuildingOfKind, &BuildingCount, &BuildingStaff, &BuildingEfficiency, &mut BuildingLogistics)>,
    kinds: Query<&BuildingKindLogistics>,
) {
    for (of_kind, count, staff, efficiency, mut logistics) in &mut buildings {
        let Ok(per_day) = kinds.get(of_kind.0) else { continue };

        // A new day: it can move as many goods as its workers get done. What it left unused yesterday
        // is gone.
        *logistics = BuildingLogistics { capacity: scale(per_day.0 * count.0, staff.share() * efficiency.0), used: 0 };
    }
}
