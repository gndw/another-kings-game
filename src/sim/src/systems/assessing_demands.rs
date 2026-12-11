use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;

/// The town administration takes stock each day, after the day's production in
/// [`OnDay`](super::OnDay): it adds up what its town needs a day (its people's needs and what
/// its buildings consume), keeps
/// `BuildingKindReserveDays` days of that as the town's reserve (`BuildingReserves`). When the
/// storehouses hold less than half the reserve of a resource, it posts the whole shortfall as the
/// town's demand (`BuildingDemands`), for the kingdom's steward
/// ([`stewarding_trade`](super::stewarding_trade)) to fill: a town orders a full top-up once it
/// runs low, rather than a little every day.
pub fn assessing_demands(
    settlements: Query<(&SettlementBuildings, &SettlementPopulation)>,
    buildings: Query<(&BuildingOfKind, &BuildingLevel, &BuildingCount)>,
    kinds: Query<(&BuildingKindUpgrades, Option<&BuildingKindConsumes>, Option<&BuildingKindReserveDays>)>,
    populations: Query<&PopulationNeeds>,
    stockpiles: Query<&BuildingStockpile>,
    mut administrations: Query<(&mut BuildingDemands, &mut BuildingReserves)>,
) {
    for (settlement_buildings, population) in &settlements {
        let mut needs: BTreeMap<Entity, u32> = BTreeMap::new();
        for group in &population.0 {
            for need in populations.get(group.population).map(|n| n.0.as_slice()).unwrap_or_default() {
                *needs.entry(need.resource).or_default() += need.amount * group.count;
            }
        }
        let mut held: BTreeMap<Entity, u32> = BTreeMap::new();
        let mut administration = None;
        for building in settlement_buildings.iter() {
            let Ok((of_kind, level, count)) = buildings.get(building) else { continue };
            let Ok((upgrades, consumes, reserve_days)) = kinds.get(of_kind.0) else { continue };
            let Some(m) = upgrades.scaled(level.0, count.0) else { continue };
            for (r, n) in daily_needs(consumes, m) {
                *needs.entry(r).or_default() += n;
            }
            if let Ok(stockpile) = stockpiles.get(building) {
                for (&r, &n) in &stockpile.0 {
                    *held.entry(r).or_default() += n;
                }
            }
            if let Some(days) = reserve_days {
                administration.get_or_insert((building, days.0));
            }
        }
        let Some((administration, days)) = administration else { continue };
        let Ok((mut demands, mut reserves)) = administrations.get_mut(administration) else { continue };
        reserves.0 = needs.iter().map(|(&r, &n)| (r, n * days)).collect();
        demands.0 = reserves
            .0
            .iter()
            .filter_map(|(&r, &reserve)| {
                let have = held.get(&r).copied().unwrap_or(0);
                (have < reserve / 2).then(|| (r, reserve - have))
            })
            .collect();
    }
}
