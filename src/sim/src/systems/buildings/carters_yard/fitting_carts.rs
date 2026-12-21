use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::resources::Routes;

pub fn fitting_carts(
    routes: Res<Routes>,
    mut agreements: Query<(&AgreementRoute, &AgreementAim, &AgreementHistory, &mut AgreementCarts)>,
    settlements: Query<(Entity, &SettlementBuildings)>,
    mut buildings: Query<(&BuildingOfKind, &mut BuildingCount)>,
    kinds: Query<&BuildingKindWagons>,
) {
    let mut yard_of: BTreeMap<Entity, (Entity, u32, u32)> = BTreeMap::new();
    for (town, list) in &settlements {
        for b in list.iter() {
            let Ok((kind, _)) = buildings.get(b) else { continue };
            if let Ok(w) = kinds.get(kind.0) {
                yard_of.entry(town).or_insert((b, w.count.max(1), w.capacity));
            }
        }
    }

    let mut fleet: BTreeMap<Entity, u32> = BTreeMap::new();
    for (route, aim, history, mut carts) in &mut agreements {
        let (from_yard, to_yard) = (yard_of.get(&route.from), yard_of.get(&route.to));
        let capacity = match route.kind {
            AgreementKind::PortPurchase => to_yard.or(from_yard),
            _ => from_yard.or(to_yard),
        }
        .map_or(0, |&(_, _, c)| c);
        let days = routes.days(route.from, route.to).unwrap_or(1);
        let wanted = if capacity == 0 { 0 } else { carts_for(history.peak(aim.movable), capacity, days) };
        let fitted = AgreementCarts::split(route, wanted, from_yard.is_some(), to_yard.is_some());
        if *carts != fitted {
            *carts = fitted;
        }
        for town in [route.from, route.to] {
            if let Some(&(yard, ..)) = yard_of.get(&town) {
                *fleet.entry(yard).or_default() += carts.of(route, town);
            }
        }
    }

    for &(yard, per, _) in yard_of.values() {
        if let Ok((_, mut count)) = buildings.get_mut(yard) {
            let fits = fleet.get(&yard).copied().unwrap_or(0).div_ceil(per);
            if count.0 != fits {
                count.0 = fits;
            }
        }
    }
}
