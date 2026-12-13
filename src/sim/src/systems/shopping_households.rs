use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use super::KingdomTreasuries;
use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::{Calendar, Coinage, GameDate, YearDay};

/// A household at the market, while it fills its basket.
struct Shopper {
    household: Entity,
    /// What it has left to spend, in the smallest coin.
    money: u64,
    basket: BTreeMap<Entity, u32>,
    /// The best lifestyle it can live tomorrow so far; `None` if only the worst.
    lifestyle: Option<Entity>,
}

pub fn shopping_households(
    coinage: Res<Coinage>,
    date: Res<GameDate>,
    calendar: Res<Calendar>,
    settlements: Query<(Entity, &SettlementBuildings, &SettlementHouseholds)>,
    buildings: Query<(&BuildingOfKind, &BuildingStaff)>,
    markets: Query<(), With<BuildingKindMarketplace>>,
    prices: Query<&ResourcePrice>,
    populations: Query<&PopulationLifestyles>,
    lifestyles: Query<&LifestyleNeeds>,
    mut households: Query<(&HouseholdClass, &HouseholdSize, &mut HouseholdLifestyle, &mut HouseholdInventory, &mut HouseholdCoins)>,
    mut stockpiles: Query<&mut BuildingStockpile>,
    mut logistics: Query<&mut BuildingLogistics>,
    employees: Query<&BuildingHouseholds>,
    mut treasuries: KingdomTreasuries,
    mut log: MessageWriter<ActionMessage>,
) {
    for (settlement, settlement_buildings, settlement_households) in &settlements {
        // The town's market, if it has one with workers, and the kingdom's treasury, which gets the money.
        let market = settlement_buildings
            .iter()
            .find(|&b| buildings.get(b).is_ok_and(|(kind, staff)| markets.contains(kind.0) && staff.share() > 0.0));
        let mut treasury = treasuries.of(settlement);

        // What it has for sale: everything in the storehouses. Nothing if there is nowhere to buy.
        let stores: Vec<Entity> = settlement_buildings.iter().filter(|&b| stockpiles.contains(b)).collect();
        let mut stock: BTreeMap<Entity, u32> = BTreeMap::new();
        if market.is_some() && treasury.is_some() {
            for stockpile in stores.iter().filter_map(|&s| stockpiles.get(s).ok()) {
                for (&r, &n) in &stockpile.0 {
                    *stock.entry(r).or_default() += n;
                }
            }
        }

        // How many goods the market can still sell today, as far as its workers get.
        let mut left = market.and_then(|m| logistics.get(m).ok()).map_or(0, |l| l.left());

        // The market's own workers shop before anyone else, as a market run by hungry people sells even
        // less. The others start from a place far from yesterday's, so when goods or the market fall short
        // it isn't always the same ones who miss out.
        let staff: Vec<Entity> = market.and_then(|m| employees.get(m).ok()).into_iter().flat_map(|h| h.iter()).collect();
        let others: Vec<Entity> = settlement_households.iter().filter(|h| !staff.contains(h)).collect();
        let start = calendar.days_until(YearDay { month: 1, day: 1 }, date.year_day()) as usize * 997 % others.len().max(1);
        let mut shoppers: Vec<Shopper> = staff
            .iter()
            .chain(&others[start..])
            .chain(&others[..start])
            .filter_map(|&household| {
                let (_, _, _, _, purse) = households.get(household).ok()?;
                Some(Shopper { household, money: coinage.worth(&purse.0), basket: BTreeMap::new(), lifestyle: None })
            })
            .collect();

        // Every household shops for tomorrow, those without a job from their savings. They go round once
        // for each lifestyle, the least efficient first: everyone fills a basket to live at least poorly
        // before anyone adds to theirs to live better. One that lacks nothing for a lifestyle can live it
        // without buying; the worst is for those who can't live any other.
        let rounds = shoppers
            .iter()
            .filter_map(|s| populations.get(households.get(s.household).ok()?.0.0).ok())
            .map(|of_class| of_class.0.len().saturating_sub(1))
            .max()
            .unwrap_or(0);
        let workers = staff.len().min(shoppers.len());
        let (first, rest) = shoppers.split_at_mut(workers);
        for group in [first, rest] {
            for rung in (0..rounds).rev() {
                for shopper in &mut *group {
                    let Ok((class, size, _, inventory, _)) = households.get(shopper.household) else { continue };
                    let Some(&lifestyle) = populations.get(class.0).ok().and_then(|of_class| {
                        // Leave out the worst one.
                        of_class.0.split_last().and_then(|(_, better)| better.get(rung))
                    }) else {
                        continue;
                    };
                    let Ok(needs) = lifestyles.get(lifestyle) else { continue };

                    // What it still lacks for it, with what it owns and has in its basket.
                    let lacks: Vec<(Entity, u32)> = needs
                        .of(size.0)
                        .iter()
                        .map(|need| {
                            let has = inventory.get(need.resource) + shopper.basket.get(&need.resource).copied().unwrap_or(0);
                            (need.resource, need.amount.saturating_sub(has))
                        })
                        .filter(|&(_, n)| n > 0)
                        .collect();

                    // Take it, if all of it is for sale, the market can still sell that much and it has the money.
                    let goods: u32 = lacks.iter().map(|(_, n)| n).sum();
                    let cost = basket_cost(&lacks, &prices);
                    let for_sale = lacks.iter().all(|(r, n)| stock.get(r).is_some_and(|held| held >= n));
                    if !for_sale || goods > left || cost > shopper.money {
                        continue;
                    }
                    for (r, n) in lacks {
                        stock.entry(r).and_modify(|held| *held -= n);
                        *shopper.basket.entry(r).or_default() += n;
                    }
                    left -= goods;
                    shopper.money -= cost;
                    shopper.lifestyle = Some(lifestyle);
                }
            }
        }

        // Each pays for its basket and takes it home, and lives tomorrow as well as it could afford, or
        // the worst way, on what it has left.
        let mut sold: BTreeMap<Entity, u32> = BTreeMap::new();
        let mut earned = 0;
        for shopper in shoppers {
            let Ok((class, _, mut lifestyle, mut inventory, mut purse)) = households.get_mut(shopper.household) else { continue };
            if let Some(next) = shopper.lifestyle.or_else(|| populations.get(class.0).ok()?.worst()) {
                lifestyle.0 = next;
            }
            let cost = coinage.worth(&purse.0) - shopper.money;
            let Some(coins) = coinage.pay(&mut purse.0, cost) else { continue };
            if let Some(treasury) = &mut treasury {
                coinage.put(&mut treasury.0, coins);
            }
            for (r, n) in shopper.basket {
                *sold.entry(r).or_default() += n;
                inventory.put(r, n);
            }
            earned += cost;
        }
        if let Some(mut logistics) = market.and_then(|m| logistics.get_mut(m).ok()) {
            logistics.used += sold.values().sum::<u32>();
        }

        // Take what was sold out of the storehouses, in order.
        for (&r, &n) in &sold {
            let mut left = n;
            for &store in &stores {
                if let Ok(mut stockpile) = stockpiles.get_mut(store) {
                    left -= stockpile.take(r, left);
                }
            }
        }

        // Log the day's sales as one entry.
        if let Some(market) = market {
            log.write_batch(ActionMessage::of(market, sold, |goods| Action::Retailed { goods, money: earned }));
        }
    }
}

/// What the `(resource, amount)`s cost at the market, in the smallest coin.
pub fn basket_cost(basket: &[(Entity, u32)], prices: &Query<&ResourcePrice>) -> u64 {
    basket.iter().map(|&(r, n)| n as u64 * prices.get(r).map_or(0, |p| p.0)).sum()
}
