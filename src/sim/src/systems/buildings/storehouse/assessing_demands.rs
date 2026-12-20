use std::collections::{BTreeMap, BTreeSet};

use bevy_ecs::prelude::*;

use crate::systems::{HarvestDays, TownStock, Wages, basket_cost};
use crate::components::*;

pub fn assessing_demands(
    harvests: HarvestDays,
    stock: TownStock,
    settlements: Query<(Entity, &SettlementBuildings, Option<&SettlementHouseholds>)>,
    buildings: Query<(&BuildingOfKind, &BuildingCount, &BuildingEnabled, Has<BuildingKeeper>)>,
    kinds: Query<Option<&BuildingKindConsumes>>,
    prices: Query<&ResourcePrice>,
    populations: Query<&PopulationLifestyles>,
    lifestyles: Query<&LifestyleNeeds>,
    shoppers: Query<(&HouseholdClass, &HouseholdSize, &HouseholdJob)>,
    wages: Wages,
    stockpiles: Query<&BuildingStockpile>,
    mut keepers: Query<(&mut BuildingNeeds, &mut BuildingDemands, &mut BuildingReserves, &mut BuildingProvisions)>,
) {
    let (until_harvest, until_next_harvest) = harvests.until();

    let mut bought: BTreeMap<(Entity, u32, u64), Vec<(Entity, u32)>> = BTreeMap::new();
    let buys = |class: Entity, size: u32, wage: u64| -> Vec<(Entity, u32)> {
        let Ok(of_class) = populations.get(class) else { return Vec::new() };
        of_class
            .0
            .iter()
            .filter_map(|&l| Some(lifestyles.get(l).ok()?.of(size).iter().map(|a| (a.resource, a.amount)).collect::<Vec<_>>()))
            .find(|needs| basket_cost(needs.iter().copied(), &prices) <= wage)
            .unwrap_or_default()
    };

    for (settlement, settlement_buildings, households) in &settlements {
        let mut needs = BuildingNeeds::default();
        for household in households.into_iter().flat_map(|h| h.iter()) {
            let Ok((class, size, job)) = shoppers.get(household) else { continue };
            let wage = wages.of(job.0, class.0);
            for &(r, n) in bought.entry((class.0, size.0, wage)).or_insert_with(|| buys(class.0, size.0, wage)).iter() {
                *needs.households.entry(r).or_default() += n;
            }
        }

        let mut held: BTreeMap<Entity, u32> = BTreeMap::new();
        let mut keeper = None;
        for building in settlement_buildings.iter() {
            let Ok((of_kind, count, enabled, keeps)) = buildings.get(building) else { continue };
            let Ok(consumes) = kinds.get(of_kind.0) else { continue };
            for (r, n) in daily_needs(consumes.filter(|_| enabled.0), count.0) {
                *needs.buildings.entry(r).or_default() += n;
            }
            if let Ok(stockpile) = stockpiles.get(building) {
                for (&r, &n) in &stockpile.0 {
                    *held.entry(r).or_default() += n;
                }
            }
            if keeps {
                keeper.get_or_insert(building);
            }
        }

        let Some(keeper) = keeper else { continue };
        let Ok((mut daily, mut demands, mut reserves, mut provisions)) = keepers.get_mut(keeper) else { continue };

        let total = needs.total();
        let lasting = |until: &BTreeMap<Entity, u32>| -> BTreeMap<Entity, u32> {
            let mut goods: BTreeSet<Entity> = total.keys().copied().collect();
            goods.extend(stock.resources(settlement));
            goods
                .into_iter()
                .map(|r| {
                    let n = total.get(&r).copied().unwrap_or(0);
                    let sizes = stock.plan(settlement, r).map(|p| p.sizes(n, until.get(&r).copied().unwrap_or(0))).unwrap_or_default();
                    (r, sizes.iter().sum())
                })
                .filter(|&(_, n)| n > 0)
                .collect()
        };
        reserves.0 = lasting(&until_harvest);

        provisions.0 = lasting(&until_next_harvest);

        demands.0 = reserves
            .0
            .iter()
            .map(|(&r, &reserve)| (r, reserve.saturating_sub(held.get(&r).copied().unwrap_or(0))))
            .filter(|&(_, short)| short > 0)
            .collect();
        *daily = needs;
    }
}
