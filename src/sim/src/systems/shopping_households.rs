use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use super::KingdomTreasuries;
use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::{Coinage, GameDate};

pub fn shopping_households(
    coinage: Res<Coinage>,
    date: Res<GameDate>,
    settlements: Query<(Entity, &SettlementBuildings, &SettlementHouseholds)>,
    buildings: Query<(&BuildingOfKind, &BuildingStatus)>,
    markets: Query<(), With<BuildingKindMarketplace>>,
    prices: Query<&ResourcePrice>,
    populations: Query<&PopulationLifestyles>,
    lifestyles: Query<&LifestyleNeeds>,
    mut households: Query<(&HouseholdClass, &HouseholdSize, &mut HouseholdLifestyle, &mut HouseholdInventory, &mut HouseholdCoins)>,
    mut stockpiles: Query<&mut BuildingStockpile>,
    mut treasuries: KingdomTreasuries,
    mut log: MessageWriter<ActionMessage>,
) {
    for (settlement, settlement_buildings, settlement_households) in &settlements {
        // The town's market, if it has one with workers, and the kingdom's treasury, which gets the money.
        let market = settlement_buildings
            .iter()
            .find(|&b| buildings.get(b).is_ok_and(|(kind, status)| markets.contains(kind.0) && *status == BuildingStatus::Active));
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

        // Every household shops for tomorrow, those without a job from their savings. Start from another
        // one each day, so when goods are short it isn't always the same ones who miss out.
        let shoppers: Vec<Entity> = settlement_households.iter().filter(|&h| households.contains(h)).collect();
        let start = date.day as usize % shoppers.len().max(1);
        let mut sold: BTreeMap<Entity, u32> = BTreeMap::new();
        let mut earned = 0;
        for &shopper in shoppers[start..].iter().chain(&shoppers[..start]) {
            let Ok((class, size, mut lifestyle, mut inventory, mut purse)) = households.get_mut(shopper) else { continue };
            let Ok(of_class) = populations.get(class.0) else { continue };
            let money = coinage.worth(&purse.0);

            // Find the best lifestyle it can live tomorrow: what it lacks for it is for sale, and it has
            // the money.
            let choice = of_class.0.iter().find_map(|&l| {
                let lacks: Vec<(Entity, u32)> = lifestyles
                    .get(l)
                    .ok()?
                    .of(size.0)
                    .iter()
                    .map(|need| (need.resource, need.amount.saturating_sub(inventory.get(need.resource))))
                    .filter(|&(_, n)| n > 0)
                    .collect();
                let for_sale = lacks.iter().all(|(r, n)| stock.get(r).is_some_and(|held| held >= n));
                let cost = basket_cost(&lacks, &prices);
                (for_sale && cost <= money).then_some((l, lacks, cost))
            });

            // One that can't afford any lives the worst way, on what it has left.
            let Some((best, basket, cost)) = choice else {
                if let Some(worst) = of_class.worst() {
                    lifestyle.0 = worst;
                }
                continue;
            };

            // Buy it, and live that way.
            let Some(coins) = coinage.pay(&mut purse.0, cost) else { continue };
            if let Some(treasury) = &mut treasury {
                coinage.put(&mut treasury.0, coins);
            }
            for (r, n) in basket {
                stock.entry(r).and_modify(|held| *held -= n);
                *sold.entry(r).or_default() += n;
                inventory.put(r, n);
            }
            earned += cost;
            lifestyle.0 = best;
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
