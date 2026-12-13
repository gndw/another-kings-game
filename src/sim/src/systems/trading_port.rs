use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use super::{KingdomStores, Shipments, Town, affordable, cost};
use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::Coinage;

pub fn trading_port(
    coinage: Res<Coinage>,
    prices: Query<(Entity, &ResourcePrice)>,
    capitals: Query<&SettlementCapitalOf>,
    kingdom_of: Query<&SettlementKingdom>,
    port_kinds: Query<&BuildingKindPort>,
    ports: Query<(Entity, &BuildingOfKind, &BuildingCount, &BuildingStaff, &BuildingEfficiency, &BuildingSettlement)>,
    offices: Query<(Entity, &BuildingSettlement), With<BuildingTreasury>>,
    mut treasuries: Query<&mut BuildingTreasury>,
    mut markets: Query<&mut BuildingMarket>,
    mut logistics: Query<&mut BuildingLogistics>,
    mut stores: KingdomStores,
    mut log: MessageWriter<ActionMessage>,
) {
    // Every kingdom's steward's office, with its kingdom and towns.
    let stewards: Vec<(Entity, Entity, Vec<Town>)> = offices
        .iter()
        .filter_map(|(office, located)| {
            let kingdom = capitals.get(located.0).ok()?.get();
            Some((office, kingdom, stores.towns(kingdom)))
        })
        .collect();

    // The most valuable goods are shipped first.
    let mut by_price: Vec<(Entity, f64)> = prices.iter().map(|(r, p)| (r, p.0 as f64)).collect();
    by_price.sort_by(|a, b| b.1.total_cmp(&a.1));

    // What each steward has sold overseas today, through any port. The lists keep showing what was
    // offered.
    let mut sold_today: BTreeMap<(Entity, Entity), u32> = BTreeMap::new();
    let mut shipments = Shipments::default();
    for (port, of_kind, count, staff, efficiency, located) in &ports {
        let Ok(kind) = port_kinds.get(of_kind.0) else { continue };
        let Ok(kingdom) = kingdom_of.get(located.0) else { continue };
        let Some((office, _, towns)) = stewards.iter().find(|(_, k, _)| *k == kingdom.0) else { continue };

        // The steward puts on the port's lists what is left after trading with other kingdoms.
        let Ok(market) = markets.get(*office).cloned() else { continue };
        if let Ok(mut port_market) = markets.get_mut(port) {
            *port_market = BuildingMarket { resale: 0, ..market.clone() };
        }
        let Ok(mut money) = treasuries.get(*office).map(|t| coinage.worth(&t.0)) else { continue };
        let mut cargo = kind.cargo(count.0, staff.share() * efficiency.0);

        // Buy what the kingdom demands, the most urgent first, as far as there is cargo room, storage
        // room and money.
        let mut bought = Vec::new();
        let mut spent = 0;
        for (resource, want) in stores.most_urgent_first(towns, &market.demand) {
            let Ok((_, price)) = prices.get(resource) else { continue };
            let price = price.0 as f64 * kind.buys_at;
            let amount = want.min(cargo).min(stores.importable(towns, resource)).min(affordable(money, price));
            stores.import(towns, resource, amount, located.0, Origin::Overseas, &mut shipments);
            cargo -= amount;
            money -= cost(amount, price);
            spent += cost(amount, price);
            bought.push((resource, amount));
        }
        log.write_batch(ActionMessage::of(port, bought, |goods| Action::Bought { from: None, goods, money: spent }));

        // Sell what the kingdom supplies.
        let mut sold: BTreeMap<Entity, u32> = BTreeMap::new();
        let mut earned = 0;
        for &(resource, price) in &by_price {
            let already = sold_today.entry((*office, resource)).or_default();
            let supply = market.supply.get(&resource).copied().unwrap_or(0).saturating_sub(*already);
            let amount = supply.min(cargo).min(stores.exportable(towns, resource));
            stores.export(towns, resource, amount, located.0, &mut shipments);
            *already += amount;
            cargo -= amount;
            earned += cost(amount, price * kind.sells_at);
            *sold.entry(resource).or_default() += amount;
        }

        // Fill the cargo room that is left with other kingdoms' supply: buy it and sell it on the same
        // day, so it never enters the storehouses and needs no money up front. Each seller's steward's office
        // brings its own goods, so only as many as it can still move today.
        let mut dues = Vec::new();
        let mut spare = cargo.min(market.resale);
        for (seller, seller_kingdom, seller_towns) in stewards.iter().filter(|(_, k, _)| *k != kingdom.0) {
            let Ok(supply) = markets.get(*seller).map(|m| m.supply.clone()) else { continue };
            let Ok(mut logistics) = logistics.get_mut(*seller) else { continue };
            let mut resold = Vec::new();
            let mut paid = 0;
            for &(resource, price) in &by_price {
                let already = sold_today.entry((*seller, resource)).or_default();
                let offered = supply.get(&resource).copied().unwrap_or(0).saturating_sub(*already);
                let amount = offered.min(spare).min(logistics.left()).min(stores.exportable(seller_towns, resource));
                stores.export(seller_towns, resource, amount, located.0, &mut shipments);
                *already += amount;
                spare -= amount;
                logistics.used += amount;
                paid += cost(amount, price * kind.resale_at);
                earned += cost(amount, price * kind.sells_at);
                *sold.entry(resource).or_default() += amount;
                resold.push((resource, amount));
            }

            // Note what the other kingdom is owed, and log the trade on both sides.
            dues.push((*seller, paid));
            let goods = resold.iter().copied();
            log.write_batch(ActionMessage::of(port, goods, |goods| Action::Bought { from: Some(*seller_kingdom), goods, money: paid }));
            log.write_batch(ActionMessage::of(*seller, resold, |goods| Action::Sold { to: Some(kingdom.0), goods, money: paid }));
        }
        log.write_batch(ActionMessage::of(port, sold, |goods| Action::Sold { to: None, goods, money: earned }));

        // Settle the day in coins: what was bought overseas goes out, what was sold there comes in, and
        // the other kingdoms are paid.
        if let Ok(mut treasury) = treasuries.get_mut(*office) {
            coinage.pay(&mut treasury.0, spent);
            coinage.put(&mut treasury.0, coinage.coins(earned));
        }
        for (seller, owed) in dues {
            let coins = treasuries.get_mut(*office).ok().and_then(|mut treasury| coinage.pay(&mut treasury.0, owed));
            if let (Some(coins), Ok(mut treasury)) = (coins, treasuries.get_mut(seller)) {
                coinage.put(&mut treasury.0, coins);
            }
        }
    }
    shipments.log(&mut log);
}
