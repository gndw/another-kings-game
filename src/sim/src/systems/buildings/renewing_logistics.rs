use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;

pub fn renewing_logistics(
    mut buildings: Query<(
        &BuildingOfKind,
        &BuildingCount,
        &BuildingStaff,
        &BuildingEfficiency,
        &BuildingSettlement,
        &mut BuildingLogistics,
        Option<&BuildingExtraJobs>,
        Option<&BuildingCartsAway>,
        Option<&mut BuildingErrands>,
    )>,
    kinds: Query<(Option<&BuildingKindLogistics>, Option<&BuildingKindCarts>, Has<BuildingKindStewardship>)>,
    kingdoms: Query<&SettlementKingdom>,
) {
    // How many carts each kingdom has on the road.
    let mut on_the_road: BTreeMap<Entity, u32> = BTreeMap::new();
    for (_, _, _, _, located, _, _, away, _) in &buildings {
        if let (Some(away), Ok(kingdom)) = (away, kingdoms.get(located.0)) {
            *on_the_road.entry(kingdom.0).or_default() += away.total;
        }
    }

    for (of_kind, count, staff, efficiency, located, mut logistics, extra, away, errands) in &mut buildings {
        let Ok((limit, carts, stewards)) = kinds.get(of_kind.0) else { continue };

        // A new day: a market can sell as many goods as its workers get done, and a steward's office direct as
        // many carts, less those on the road already.
        let capacity = limit.map_or(0, |l| scale(l.0 * count.0, staff.share() * efficiency.0));
        let used = kingdoms.get(located.0).ok().filter(|_| stewards).and_then(|k| on_the_road.get(&k.0)).copied().unwrap_or(0);
        *logistics = BuildingLogistics { capacity, used };

        // A carters' yard can move as many goods as the carts that are home carry: one for each worker, extra
        // ones too. They start the day with nothing done.
        if let Some(c) = carts {
            let home = (staff.assigned + extra.map_or(0, |e| e.filled)).saturating_sub(away.map_or(0, |a| a.total));
            logistics.capacity = scale(c.load * c.trips_per_day, efficiency.0) * home;
        }
        if let Some(mut errands) = errands {
            *errands = BuildingErrands::default();
        }
    }
}
