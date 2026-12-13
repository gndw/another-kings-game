use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::systems::{Carters, KingdomStores, Town, Trip, affordable, cost, is_urgent};
use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::Coinage;

pub fn trading_kingdoms(
    coinage: Res<Coinage>,
    prices: Query<&ResourcePrice>,
    capitals: Query<&SettlementCapitalOf>,
    offices: Query<(Entity, &BuildingSettlement), With<BuildingTreasury>>,
    mut markets: Query<(&mut BuildingMarket, &mut BuildingTreasury)>,
    mut stores: KingdomStores,
    mut carters: Carters,
) {
    // Every kingdom's steward's office, with its kingdom and towns.
    let stewards: Vec<(Entity, Entity, Vec<Town>)> = offices
        .iter()
        .filter_map(|(office, located)| {
            let kingdom = capitals.get(located.0).ok()?.get();
            Some((office, kingdom, stores.towns(kingdom)))
        })
        .collect();

    for (buyer, buyer_kingdom, buyer_towns) in &stewards {
        // What its towns still demand, what runs out first at the top.
        let mut wants: Vec<(&Town, Entity, u32, f32)> = buyer_towns
            .iter()
            .flat_map(|town| stores.demands(town).into_iter().map(move |(r, n)| (town, r, n)))
            .map(|(town, r, n)| (town, r, n, stores.days_left(town, r)))
            .collect();
        wants.sort_by(|a, b| a.3.total_cmp(&b.3));

        for (town, resource, want, days_left) in wants {
            let Ok(price) = prices.get(resource).map(|p| p.0 as f64) else { continue };

            // Which of the other kingdoms' towns can spare it, the nearest first.
            let mut sellers: Vec<(Entity, Entity, &Town, u32)> = stewards
                .iter()
                .filter(|(office, _, _)| office != buyer)
                .flat_map(|(office, kingdom, towns)| towns.iter().map(move |t| (*office, *kingdom, t)))
                .filter(|(_, _, t)| stores.surplus(t, resource) > 0)
                .filter_map(|(office, kingdom, t)| Some((office, kingdom, t, carters.days(town.settlement, t.settlement)?)))
                .collect();
            sellers.sort_by_key(|&(_, _, _, days)| days);

            let mut left = want;
            for (seller, seller_kingdom, from, days) in sellers {
                let Ok([(mut buyer_market, mut buyer_treasury), (mut seller_market, mut seller_treasury)]) = markets.get_many_mut([*buyer, seller])
                else {
                    continue;
                };

                // Buy as much as both stewards list, there is room for, the treasury can pay and the town's
                // own carts can fetch.
                let listed = |list: &BTreeMap<Entity, u32>| list.get(&resource).copied().unwrap_or(0);
                let amount = left
                    .min(listed(&buyer_market.demand))
                    .min(listed(&seller_market.supply))
                    .min(stores.surplus(from, resource))
                    .min(stores.room(town))
                    .min(affordable(coinage.worth(&buyer_treasury.0), price));
                let amount = carters.crew(*buyer, town, false).takes(amount, is_urgent(days_left, days * 2));
                let trip = Trip { office: *buyer, home: town, to: from, errand: ConvoyErrand::Fetch, resource, amount, origin: Origin::Abroad };
                let amount = carters.send(&mut stores, trip);
                if amount == 0 {
                    continue;
                }

                // Hand over the coins, and take the trade off both lists.
                let money = cost(amount, price);
                if let Some(coins) = coinage.pay(&mut buyer_treasury.0, money) {
                    coinage.put(&mut seller_treasury.0, coins);
                }
                buyer_market.traded(resource, amount);
                seller_market.traded(resource, amount);
                left -= amount;

                // Log the trade on both steward's offices.
                let goods = [(resource, amount)];
                carters.log.write_batch(ActionMessage::of(*buyer, goods, |goods| Action::Bought { from: Some(seller_kingdom), goods, money }));
                carters.log.write_batch(ActionMessage::of(seller, goods, |goods| Action::Sold { to: Some(*buyer_kingdom), goods, money }));
            }
        }
    }
}
