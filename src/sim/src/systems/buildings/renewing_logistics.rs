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
        Option<&BuildingCartsAway>,
    )>,
    kinds: Query<(Option<&BuildingKindLogistics>, Has<BuildingKindStewardship>)>,
    kingdoms: Query<&SettlementKingdom>,
) {
    // How many carts each kingdom has on the road.
    let mut on_the_road: BTreeMap<Entity, u32> = BTreeMap::new();
    for (_, _, _, _, located, _, away) in &buildings {
        if let (Some(away), Ok(kingdom)) = (away, kingdoms.get(located.0)) {
            *on_the_road.entry(kingdom.0).or_default() += away.total;
        }
    }

    for (of_kind, count, staff, efficiency, located, mut logistics, away) in &mut buildings {
        let Ok((limit, stewards)) = kinds.get(of_kind.0) else { continue };

        // A carters' yard has one cart for each worker, less those on the road already.
        if let Some(away) = away {
            *logistics = BuildingLogistics { capacity: staff.assigned, used: away.total };
            continue;
        }

        // A new day: a market can sell as many goods as its workers get done, and a steward's office direct as
        // many carts, less those on the road already.
        let capacity = limit.map_or(0, |l| scale(l.0 * count.0, staff.share() * efficiency.0));
        let used = kingdoms.get(located.0).ok().filter(|_| stewards).and_then(|k| on_the_road.get(&k.0)).copied().unwrap_or(0);
        *logistics = BuildingLogistics { capacity, used };
    }
}
