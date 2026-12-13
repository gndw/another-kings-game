use bevy_ecs::prelude::*;

use super::{KingdomStores, Shipments, Town, affordable, cost};
use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::Coinage;

pub fn trading_kingdoms(
    coinage: Res<Coinage>,
    prices: Query<&ResourcePrice>,
    capitals: Query<&SettlementCapitalOf>,
    offices: Query<(Entity, &BuildingSettlement), With<BuildingTreasury>>,
    mut markets: Query<(&mut BuildingMarket, &mut BuildingTreasury, &mut BuildingLogistics)>,
    mut stores: KingdomStores,
    mut log: MessageWriter<ActionMessage>,
) {
    // Every kingdom's steward's office, with its capital, kingdom and towns.
    let stewards: Vec<(Entity, Entity, Entity, Vec<Town>)> = offices
        .iter()
        .filter_map(|(office, located)| {
            let kingdom = capitals.get(located.0).ok()?.get();
            Some((office, located.0, kingdom, stores.towns(kingdom)))
        })
        .collect();

    let mut shipments = Shipments::default();
    for (buyer, buyer_capital, buyer_kingdom, buyer_towns) in &stewards {
        // Each steward goes through what its kingdom demands, the most urgent first.
        let Ok(demand) = markets.get(*buyer).map(|(market, _, _)| market.demand.clone()) else { continue };
        for (resource, want) in stores.most_urgent_first(buyer_towns, &demand) {
            let Ok(price) = prices.get(resource).map(|p| p.0 as f64) else { continue };

            // Read the other stewards' lists for who supplies it, the most first.
            let mut sellers: Vec<(usize, u32)> = (0..stewards.len())
                .filter(|&i| stewards[i].0 != *buyer)
                .filter_map(|i| Some((i, *markets.get(stewards[i].0).ok()?.0.supply.get(&resource)?)))
                .collect();
            sellers.sort_by(|a, b| b.1.cmp(&a.1));

            let mut left = want;
            for (i, supply) in sellers {
                let (seller, seller_capital, seller_kingdom, seller_towns) = &stewards[i];
                let Ok([
                    (mut buyer_market, mut buyer_treasury, mut buyer_logistics),
                    (mut seller_market, mut seller_treasury, mut seller_logistics),
                ]) = markets.get_many_mut([*buyer, *seller])
                else {
                    continue;
                };

                // Buy as much as is offered, there is room for, the treasury can pay and both offices can
                // still move today.
                let amount = left
                    .min(supply)
                    .min(stores.exportable(seller_towns, resource))
                    .min(stores.importable(buyer_towns, resource))
                    .min(affordable(coinage.worth(&buyer_treasury.0), price))
                    .min(buyer_logistics.left())
                    .min(seller_logistics.left());
                if amount == 0 {
                    continue;
                }

                // Hand over the coins.
                let money = cost(amount, price);
                let Some(coins) = coinage.pay(&mut buyer_treasury.0, money) else { continue };
                coinage.put(&mut seller_treasury.0, coins);

                // Move the goods, and take the trade off both lists.
                stores.export(seller_towns, resource, amount, *buyer_capital, &mut shipments);
                stores.import(buyer_towns, resource, amount, *seller_capital, Origin::Abroad, &mut shipments);
                buyer_market.traded(resource, amount);
                seller_market.traded(resource, amount);
                left -= amount;
                buyer_logistics.used += amount;
                seller_logistics.used += amount;

                // Log the trade on both steward's offices.
                let goods = [(resource, amount)];
                log.write_batch(ActionMessage::of(*buyer, goods, |goods| Action::Bought { from: Some(*seller_kingdom), goods, money }));
                log.write_batch(ActionMessage::of(*seller, goods, |goods| Action::Sold { to: Some(*buyer_kingdom), goods, money }));
            }
        }
    }
    shipments.log(&mut log);
}
