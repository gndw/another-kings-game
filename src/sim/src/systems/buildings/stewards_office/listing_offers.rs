use bevy_ecs::prelude::*;

use crate::systems::KingdomStores;
use crate::components::*;

/// A kingdom sells only what it has beyond this many times its provisions, so it doesn't sell today what it buys
/// back tomorrow.
const ENOUGH_TO_SELL: f64 = 1.1;

pub fn listing_offers(
    resources: Query<Entity, With<ResourcePrice>>,
    capitals: Query<&SettlementCapitalOf>,
    kingdom_of: Query<&SettlementKingdom>,
    port_kinds: Query<&BuildingKindPort>,
    mut stewards: Query<(&BuildingEnabled, &BuildingStaff, &BuildingSettlement, &mut BuildingMarket), With<BuildingTreasury>>,
    mut ports: Query<
        (&BuildingOfKind, &BuildingCount, &BuildingStaff, &BuildingEfficiency, &BuildingSettlement, &mut BuildingMarket),
        Without<BuildingTreasury>,
    >,
    stores: KingdomStores,
) {
    for (enabled, staff, located, mut market) in &mut stewards {
        // Start from empty lists every day. If the steward's office is turned off or has no
        // workers they stay empty.
        *market = BuildingMarket::default();
        let Ok(capital_of) = capitals.get(located.0) else { continue };
        let kingdom = capital_of.get();
        let working = enabled.0 && staff.share() > 0.0;

        // Look at the kingdom as a whole, after its towns have traded with each other: one town's
        // surplus may be what another eats in spring.
        let towns = if working { stores.towns(kingdom) } else { Vec::new() };
        for resource in &resources {
            let held: u32 = towns.iter().map(|t| stores.held(t, resource) + stores.expected(t, resource)).sum();
            let provisions: u32 = towns.iter().map(|t| stores.provisions(t, resource)).sum();

            // What it holds, or has on its way, well beyond its provisions is for sale.
            let spare = held.saturating_sub((provisions as f64 * ENOUGH_TO_SELL) as u32).min(stores.exportable(&towns, resource));
            if spare > 0 {
                market.supply.insert(resource, spare);
                continue;
            }

            // Otherwise it wants what its towns still demand, up to what the kingdom is short of its
            // reserves.
            let reserves: u32 = towns.iter().map(|t| stores.reserve(t, resource)).sum();
            let demanded: u32 = towns.iter().filter_map(|t| stores.demands(t).get(&resource).copied()).sum();
            let short = demanded.min(reserves.saturating_sub(held));
            if short > 0 {
                market.demand.insert(resource, short);
            }
        }

        // Pass the lists on to the kingdom's ports. Cargo room they leave unused is offered to other
        // kingdoms, to resell their goods overseas.
        let own: u32 = market.supply.values().chain(market.demand.values()).sum();
        for (of_kind, count, port_staff, efficiency, port_located, mut port_market) in &mut ports {
            if kingdom_of.get(port_located.0).map(|k| k.0) != Ok(kingdom) {
                continue;
            }
            *port_market = BuildingMarket { resale: 0, ..market.clone() };
            let Ok(port) = port_kinds.get(of_kind.0) else { continue };
            if working {
                market.resale += port.cargo(count.0, port_staff.share() * efficiency.0).saturating_sub(own);
            }
        }
    }
}
