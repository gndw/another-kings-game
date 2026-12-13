use bevy_ecs::prelude::*;

use crate::components::*;

pub fn opening_extra_jobs(
    settlements: Query<&SettlementBuildings>,
    mut yards: Query<(
        &BuildingOfKind,
        &BuildingCount,
        &BuildingStaff,
        &BuildingEfficiency,
        &BuildingLogistics,
        &BuildingCartsAway,
        &BuildingErrands,
        &mut BuildingExtraJobs,
    )>,
    kinds: Query<(&BuildingKindCarts, &BuildingKindWorkers)>,
    producers: Query<(&BuildingOfKind, &BuildingInternalStorage)>,
    produces: Query<&BuildingKindProduces>,
) {
    for settlement_buildings in &settlements {
        let Some(yard) = settlement_buildings.iter().find(|&b| yards.contains(b)) else { continue };
        let Ok((of_kind, count, staff, efficiency, logistics, away, errands, mut extra)) = yards.get_mut(yard) else { continue };
        let Ok((carts, workers)) = kinds.get(of_kind.0) else { continue };

        // What still waits for a cart where it was made. If carts stood idle yesterday, it waits for room in
        // the storehouses instead, and more hands wouldn't help.
        let waiting: u32 = settlement_buildings
            .iter()
            .filter_map(|b| producers.get(b).ok())
            .flat_map(|(kind, storage)| produces.get(kind.0).into_iter().flat_map(|p| &p.0).map(|a| storage.get(a.resource)))
            .sum();
        let waiting = if logistics.left() > 0 { 0 } else { waiting };

        // The carts it takes to clear that in time, on top of the daily round to the market and the buildings
        // that consume something, beyond its own that are in town.
        let a_day = carts.load as f32 * carts.trips_per_day as f32 * efficiency.0;
        let goods = waiting as f32 / carts.clear_within_days as f32 + (errands.market + errands.supplies) as f32;
        let wanted = if waiting > 0 && a_day > 0.0 { (goods / a_day).ceil() as u32 } else { 0 };
        let wanted = wanted.saturating_sub(staff.assigned.saturating_sub(away.total)).min(workers.extra(count.0));

        // Take on more as soon as they are needed, for at least as long as such a job lasts; let them go only
        // once that has passed and fewer will do.
        if wanted >= extra.open && wanted > 0 {
            *extra = BuildingExtraJobs { open: wanted, days_left: carts.hire_for_days, ..*extra };
        } else if extra.days_left > 0 {
            extra.days_left -= 1;
        } else {
            extra.open = wanted;
        }
    }
}
