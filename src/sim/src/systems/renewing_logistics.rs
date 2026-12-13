use bevy_ecs::prelude::*;

use crate::components::*;

pub fn renewing_logistics(
    mut buildings: Query<(
        &BuildingOfKind,
        &BuildingCount,
        &BuildingStaff,
        &BuildingEfficiency,
        &mut BuildingLogistics,
        Option<&BuildingExtraJobs>,
        Option<&mut BuildingErrands>,
    )>,
    kinds: Query<(Option<&BuildingKindLogistics>, Option<&BuildingKindCarts>)>,
) {
    for (of_kind, count, staff, efficiency, mut logistics, extra, errands) in &mut buildings {
        let Ok((per_day, carts)) = kinds.get(of_kind.0) else { continue };

        // A new day: it can handle as many goods as its workers get done, and a carters' yard as many as
        // its carts carry, one for each worker, extra ones too. What it left unused yesterday is gone.
        let traded = per_day.map_or(0, |l| scale(l.0 * count.0, staff.share() * efficiency.0));
        let carted = carts.map_or(0, |c| scale(c.load * c.trips_per_day * (staff.assigned + extra.map_or(0, |e| e.filled)), efficiency.0));
        *logistics = BuildingLogistics { capacity: traded + carted, used: 0 };

        // Its carts start the day with nothing done.
        if let Some(mut errands) = errands {
            *errands = BuildingErrands::default();
        }
    }
}
