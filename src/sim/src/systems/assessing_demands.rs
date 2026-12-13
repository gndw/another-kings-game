use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::resources::{Calendar, GameDate};

pub fn assessing_demands(
    date: Res<GameDate>,
    calendar: Res<Calendar>,
    seasonal: Query<(&BuildingKindProduces, &BuildingKindSeason)>,
    settlements: Query<(&SettlementBuildings, Option<&SettlementHouseholds>)>,
    buildings: Query<(&BuildingOfKind, &BuildingCount)>,
    kinds: Query<(Option<&BuildingKindConsumes>, Option<&BuildingKindReserveDays>)>,
    lifestyles: Query<&LifestyleNeeds>,
    workers: Query<(&HouseholdLifestyle, &HouseholdSize), With<HouseholdJob>>,
    stockpiles: Query<&BuildingStockpile>,
    mut administrations: Query<(&mut BuildingDemands, &mut BuildingReserves, &mut BuildingProvisions)>,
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

    for (settlement_buildings, households) in &settlements {
        // What the town pays its working households a day: what they need.
        let mut needs: BTreeMap<Entity, u32> = BTreeMap::new();
        for household in households.into_iter().flat_map(|h| h.iter()) {
            let Ok((lifestyle, size)) = workers.get(household) else { continue };
            for need in lifestyles.get(lifestyle.0).map(|n| n.of(size.0)).unwrap_or_default() {
                *needs.entry(need.resource).or_default() += need.amount;
            }
        }

        // Go through the buildings: add what they consume a day to the needs, total what the
        // storehouses hold, and find the administration with its reserve days.
        let mut held: BTreeMap<Entity, u32> = BTreeMap::new();
        let mut administration = None;
        for building in settlement_buildings.iter() {
            let Ok((of_kind, count)) = buildings.get(building) else { continue };
            let Ok((consumes, reserve_days)) = kinds.get(of_kind.0) else { continue };
            for (r, n) in daily_needs(consumes, count.0) {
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
        let Ok((mut demands, mut reserves, mut provisions)) = administrations.get_mut(administration) else { continue };

        // The reserve is that many days of the town's needs; for a resource that comes by season,
        // on top of what must last until the next harvest.
        let lasting = |until: &BTreeMap<Entity, u32>| -> BTreeMap<Entity, u32> {
            needs.iter().map(|(&r, &n)| (r, n * (days + until.get(&r).copied().unwrap_or(0)))).collect()
        };
        reserves.0 = lasting(&until_harvest);

        // What it must keep before any is sold always lasts until the next harvest, so a harvest isn't
        // sold off while it comes in.
        provisions.0 = lasting(&until_next_harvest);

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
