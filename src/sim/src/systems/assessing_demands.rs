use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;

pub fn assessing_demands(
    settlements: Query<(&SettlementBuildings, &SettlementPopulation)>,
    buildings: Query<(&BuildingOfKind, &BuildingLevel, &BuildingCount)>,
    kinds: Query<(&BuildingKindUpgrades, Option<&BuildingKindConsumes>, Option<&BuildingKindReserveDays>)>,
    populations: Query<&PopulationNeeds>,
    stockpiles: Query<&BuildingStockpile>,
    mut administrations: Query<(&mut BuildingDemands, &mut BuildingReserves)>,
) {
    for (settlement_buildings, population) in &settlements {
        // What the people need a day.
        let mut needs: BTreeMap<Entity, u32> = BTreeMap::new();
        for group in &population.0 {
            for need in populations.get(group.population).map(|n| n.0.as_slice()).unwrap_or_default() {
                *needs.entry(need.resource).or_default() += need.amount * group.count;
            }
        }

        // Go through the buildings: add what they consume a day to the needs, total what the
        // storehouses hold, and find the administration with its reserve days.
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

        // A town without an administration keeps no reserves and posts no demands.
        let Some((administration, days)) = administration else { continue };
        let Ok((mut demands, mut reserves)) = administrations.get_mut(administration) else { continue };

        // The reserve is that many days of the town's needs.
        reserves.0 = needs.iter().map(|(&r, &n)| (r, n * days)).collect();

        // Below half the reserve, demand the whole shortfall: one full top-up when stock runs low,
        // rather than a little every day. The steward fills it.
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
