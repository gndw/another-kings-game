use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::systems::{Wages, basket_cost};
use crate::components::*;
use crate::resources::{Calendar, GameDate, Routes};

pub fn assessing_demands(
    date: Res<GameDate>,
    calendar: Res<Calendar>,
    routes: Res<Routes>,
    convoys: Query<(&ConvoyErrand, &ConvoyRoute, &ConvoyCargo)>,
    seasonal: Query<(&BuildingKindProduces, &BuildingKindSeason)>,
    settlements: Query<(Entity, &SettlementBuildings, Option<&SettlementHouseholds>)>,
    buildings: Query<(&BuildingOfKind, &BuildingCount, &BuildingEnabled, Option<&BuildingConstructions>)>,
    kinds: Query<(Option<&BuildingKindConsumes>, Option<&BuildingKindReserveDays>)>,
    prices: Query<&ResourcePrice>,
    populations: Query<&PopulationLifestyles>,
    lifestyles: Query<&LifestyleNeeds>,
    shoppers: Query<(&HouseholdClass, &HouseholdSize, &HouseholdJob)>,
    wages: Wages,
    sites: Query<&ConstructionLacks>,
    stockpiles: Query<&BuildingStockpile>,
    mut keepers: Query<(&mut BuildingNeeds, &mut BuildingExpected, &mut BuildingDemands, &mut BuildingReserves, &mut BuildingProvisions)>,
) {
    // How long until the next harvest of each resource that comes by season. While a harvest is coming
    // in, only until it is all in: saving for the next one starts then.
    let mut until_harvest: BTreeMap<Entity, u32> = BTreeMap::new();
    let mut until_next_harvest: BTreeMap<Entity, u32> = BTreeMap::new();
    for (produces, season) in &seasonal {
        let until_next = calendar.days_until(date.year_day(), season.harvest);
        let since_last = calendar.days_until(season.harvest, season.harvest) - until_next;
        let days = match season.harvest_days.saturating_sub(since_last + 1) {
            0 => until_next,
            still_to_come => still_to_come,
        };
        for a in &produces.0 {
            until_harvest.entry(a.resource).and_modify(|d| *d = days.min(*d)).or_insert(days);
            until_next_harvest.entry(a.resource).and_modify(|d| *d = until_next.min(*d)).or_insert(until_next);
        }
    }

    // What a household buys a day when it spends its wage on the best lifestyle that pays for, by class,
    // size and wage. It is what towns stock up on, also while their people live worse for lack of it.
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
        // What the town's households buy a day with their wage. Those without a job have none.
        let mut needs = BuildingNeeds::default();
        for household in households.into_iter().flat_map(|h| h.iter()) {
            let Ok((class, size, job)) = shoppers.get(household) else { continue };
            let wage = wages.of(job.0, class.0);
            for &(r, n) in bought.entry((class.0, size.0, wage)).or_insert_with(|| buys(class.0, size.0, wage)).iter() {
                *needs.households.entry(r).or_default() += n;
            }
        }

        // The materials the first of its construction sites that lacks any still waits for. One site at a time:
        // room is kept free for all a town demands, and that of many sites would leave none for its food and fuel.
        let materials: BTreeMap<Entity, u32> = settlement_buildings
            .iter()
            .filter_map(|b| buildings.get(b).ok()?.3)
            .flat_map(|of_building| of_building.iter())
            .filter_map(|site| sites.get(site).ok())
            .find(|lacks| !lacks.0.is_empty())
            .map(|lacks| lacks.0.clone())
            .unwrap_or_default();

        // Go through the buildings: add what those turned on consume a day to the needs, total what the
        // storehouses hold, and find the one that keeps the reserves, with its reserve days.
        let mut held: BTreeMap<Entity, u32> = BTreeMap::new();
        let mut keeper = None;
        for building in settlement_buildings.iter() {
            let Ok((of_kind, count, enabled, _)) = buildings.get(building) else { continue };
            let Ok((consumes, reserve_days)) = kinds.get(of_kind.0) else { continue };
            for (r, n) in daily_needs(consumes.filter(|_| enabled.0), count.0) {
                *needs.buildings.entry(r).or_default() += n;
            }
            if let Ok(stockpile) = stockpiles.get(building) {
                for (&r, &n) in &stockpile.0 {
                    *held.entry(r).or_default() += n;
                }
            }
            if let Some(days) = reserve_days {
                keeper.get_or_insert((building, days.0));
            }
        }

        // A town where nothing keeps them has no reserves and posts no demands.
        let Some((keeper, days)) = keeper else { continue };
        let Ok((mut daily, mut expected, mut demands, mut reserves, mut provisions)) = keepers.get_mut(keeper) else { continue };

        // What is already on its way to its storehouses.
        expected.0.clear();
        for (errand, route, cargo) in &convoys {
            if *errand != ConvoyErrand::Export && cargo.amount > 0 && errand.goods_to(route) == settlement {
                *expected.0.entry(cargo.resource).or_default() += cargo.amount;
            }
        }

        // The reserve is that many days of the town's needs, on top of the longest it can take to fetch more;
        // for a resource that comes by season, what must last until the next harvest; and what it is waiting for to
        // build.
        let days = days + routes.farthest(settlement) * 2;
        let total = needs.total();
        let lasting = |until: &BTreeMap<Entity, u32>| -> BTreeMap<Entity, u32> {
            let mut lasting: BTreeMap<Entity, u32> =
                total.iter().map(|(&r, &n)| (r, n * (days + until.get(&r).copied().unwrap_or(0)))).collect();
            for (&r, &n) in &materials {
                *lasting.entry(r).or_default() += n;
            }
            lasting
        };
        reserves.0 = lasting(&until_harvest);

        // What it must keep before any is sold always lasts until the next harvest, so a harvest isn't
        // sold off while it comes in.
        provisions.0 = lasting(&until_next_harvest);

        // It demands whatever it is short of that, counting what is on its way. The steward sends for it in
        // full carts, so it comes a little at a time.
        demands.0 = reserves
            .0
            .iter()
            .map(|(&r, &reserve)| (r, reserve.saturating_sub(held.get(&r).copied().unwrap_or(0) + expected.0.get(&r).copied().unwrap_or(0))))
            .filter(|&(_, short)| short > 0)
            .collect();
        *daily = needs;
    }
}
