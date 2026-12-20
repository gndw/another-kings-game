use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::systems::{KingdomStores, KingdomTreasuries, StockAccess};
use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::{Calendar, Coinage, GameDate, YearDay};

struct Shopper {
    household: Entity,
    money: u64,
    basket: BTreeMap<Entity, u32>,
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
    mut logistics: Query<&mut BuildingLogistics>,
    employees: Query<&BuildingHouseholds>,
    mut stores: KingdomStores,
    access: StockAccess,
    mut treasuries: KingdomTreasuries,
    mut log: MessageWriter<ActionMessage>,
) {
    for (settlement, settlement_buildings, settlement_households) in &settlements {
        let market = settlement_buildings
            .iter()
            .find(|&b| buildings.get(b).is_ok_and(|(kind, staff)| markets.contains(kind.0) && staff.share() > 0.0));
        let mut treasury = treasuries.of(settlement);

        let town = stores.town(settlement);
        let mut stock: BTreeMap<Entity, u32> =
            town.as_ref().filter(|_| market.is_some() && treasury.is_some()).map(|t| stores.goods(t)).unwrap_or_default();
        for (&r, held) in stock.iter_mut() {
            *held = access.open(settlement, r, LocalUse::Households, *held);
        }

        let mut left = market.and_then(|m| logistics.get(m).ok()).map_or(0, |l| l.left());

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
                        of_class.0.split_last().and_then(|(_, better)| better.get(rung))
                    }) else {
                        continue;
                    };
                    let Ok(needs) = lifestyles.get(lifestyle) else { continue };

                    let lacks: Vec<(Entity, u32)> = needs
                        .of(size.0)
                        .iter()
                        .map(|need| {
                            let has = inventory.get(need.resource) + shopper.basket.get(&need.resource).copied().unwrap_or(0);
                            (need.resource, need.amount.saturating_sub(has))
                        })
                        .filter(|&(_, n)| n > 0)
                        .collect();

                    let goods: u32 = lacks.iter().map(|(_, n)| n).sum();
                    let cost = basket_cost(lacks.iter().copied(), &prices);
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

        if let Some(town) = &town {
            for (&r, &n) in &sold {
                stores.withdraw(town, r, n);
            }
        }

        if let Some(market) = market {
            log.write_batch(ActionMessage::of(market, sold, |goods| Action::Retailed { goods, money: earned }));
        }
    }
}

pub fn basket_cost(basket: impl IntoIterator<Item = (Entity, u32)>, prices: &Query<&ResourcePrice>) -> u64 {
    basket.into_iter().map(|(r, n)| n as u64 * prices.get(r).map_or(0, |p| p.0)).sum()
}
