use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::systems::{Carters, KingdomStores, Town, Trip, affordable, cost};
use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::Coinage;

/// Below this share of its reserve a kingdom buys overseas at once, rather than wait for carts to fetch what
/// another kingdom supplies.
const TOO_SHORT_TO_WAIT: f64 = 0.5;

pub fn trading_port(
    coinage: Res<Coinage>,
    prices: Query<(Entity, &ResourcePrice)>,
    capitals: Query<&SettlementCapitalOf>,
    kingdom_of: Query<&SettlementKingdom>,
    port_kinds: Query<&BuildingKindPort>,
    ports: Query<(Entity, &BuildingEnabled, &BuildingOfKind, &BuildingCount, &BuildingStaff, &BuildingEfficiency, &BuildingSettlement)>,
    offices: Query<(Entity, &BuildingSettlement), With<BuildingTreasury>>,
    mut convoys: Query<(&ConvoyErrand, &ConvoyRoute, &ConvoyDay, &mut ConvoyCargo)>,
    mut treasuries: Query<&mut BuildingTreasury>,
    mut markets: Query<&mut BuildingMarket>,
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

    // The most valuable goods are shipped first.
    let mut by_price: Vec<(Entity, f64)> = prices.iter().map(|(r, p)| (r, p.0 as f64)).collect();
    by_price.sort_by(|a, b| b.1.total_cmp(&a.1));

    for (port, enabled, of_kind, count, staff, efficiency, located) in &ports {
        // Turned off, it trades nothing, and carts with goods to sell wait there.
        if !enabled.0 {
            continue;
        }

        let Ok(kind) = port_kinds.get(of_kind.0) else { continue };
        let Ok(kingdom) = kingdom_of.get(located.0) else { continue };
        let Some((office, _, towns)) = stewards.iter().find(|(_, k, _)| *k == kingdom.0) else { continue };
        let Some(port_town) = towns.iter().find(|t| t.settlement == located.0) else { continue };

        // The steward puts on the port's lists what is left after trading with other kingdoms.
        let Ok(market) = markets.get(*office).cloned() else { continue };
        if let Ok(mut port_market) = markets.get_mut(port) {
            *port_market = BuildingMarket { resale: 0, ..market.clone() };
        }
        let Ok(mut money) = treasuries.get(*office).map(|t| coinage.worth(&t.0)) else { continue };
        let a_day = kind.cargo(count.0, staff.share() * efficiency.0);
        let mut cargo = a_day;

        // Buy what the kingdom demands and no other can supply, the most urgent first, as far as there is
        // cargo room, storage room and money. It comes into the port's own town, and the steward sends it on
        // from there.
        let mut bought = Vec::new();
        let mut spent = 0;
        for (resource, want) in stores.most_urgent_first(towns, &market.demand) {
            let Ok((_, price)) = prices.get(resource) else { continue };
            let others: u32 = stewards
                .iter()
                .filter(|(o, _, _)| o != office)
                .filter_map(|(o, _, _)| markets.get(*o).ok()?.supply.get(&resource).copied())
                .sum();
            let want = if stores.stocked(towns, resource) < TOO_SHORT_TO_WAIT { want } else { want.saturating_sub(others) };
            let price = price.0 as f64 * kind.buys_at;
            let amount = want.min(cargo).min(stores.room(port_town)).min(affordable(money, price));
            stores.put(port_town, resource, amount, Origin::Overseas);
            cargo -= amount;
            money -= cost(amount, price);
            spent += cost(amount, price);
            bought.push((resource, amount));
        }
        carters.log.write_batch(ActionMessage::of(port, bought, |goods| Action::Bought { from: None, goods, money: spent }));

        // Sell what carts brought, straight off them. Other kingdoms get their share of the price.
        let mut sold: BTreeMap<Entity, u32> = BTreeMap::new();
        let mut earned = 0;
        let mut resold: BTreeMap<Entity, (BTreeMap<Entity, u32>, u64)> = BTreeMap::new();
        let mut on_the_way = 0;
        for (errand, route, day, mut load) in &mut convoys {
            if *errand != ConvoyErrand::Export || route.to != located.0 || load.amount == 0 {
                continue;
            }
            if day.0 < route.days {
                on_the_way += load.amount;
                continue;
            }
            let Ok((_, price)) = prices.get(load.resource) else { continue };
            let amount = load.amount.min(cargo);
            load.amount -= amount;
            cargo -= amount;
            on_the_way += load.amount;
            earned += cost(amount, price.0 as f64 * kind.sells_at);
            *sold.entry(load.resource).or_default() += amount;
            if let Some(seller) = kingdom_of.get(route.home).ok().map(|k| k.0).filter(|&k| k != kingdom.0) {
                let (goods, paid) = resold.entry(seller).or_default();
                *goods.entry(load.resource).or_default() += amount;
                *paid += cost(amount, price.0 as f64 * kind.resale_at);
            }
        }

        // Then what the port's own town has to spare of the kingdom's supply.
        let mut supply = market.supply.clone();
        for &(resource, price) in &by_price {
            let listed = supply.get(&resource).copied().unwrap_or(0);
            let amount = stores.take(port_town, resource, listed.min(cargo).min(stores.surplus(port_town, resource)));
            if amount > 0 {
                supply.insert(resource, listed - amount);
            }
            cargo -= amount;
            earned += cost(amount, price * kind.sells_at);
            *sold.entry(resource).or_default() += amount;
        }
        carters.log.write_batch(ActionMessage::of(port, sold, |goods| Action::Sold { to: None, goods, money: earned }));

        // Settle the day in coins: what was bought overseas goes out, what was sold there comes in, and
        // the other kingdoms are paid. Log those trades on both sides.
        if let Ok(mut treasury) = treasuries.get_mut(*office) {
            coinage.pay(&mut treasury.0, spent);
            coinage.put(&mut treasury.0, coinage.coins(earned));
        }
        for (seller_kingdom, (goods, paid)) in resold {
            let Some((seller, _, _)) = stewards.iter().find(|(_, k, _)| *k == seller_kingdom) else { continue };
            let coins = treasuries.get_mut(*office).ok().and_then(|mut treasury| coinage.pay(&mut treasury.0, paid));
            if let (Some(coins), Ok(mut treasury)) = (coins, treasuries.get_mut(*seller)) {
                coinage.put(&mut treasury.0, coins);
            }
            let bought = ActionMessage::of(port, goods.clone(), |goods| Action::Bought { from: Some(seller_kingdom), goods, money: paid });
            let sold = ActionMessage::of(*seller, goods, |goods| Action::Sold { to: Some(kingdom.0), goods, money: paid });
            carters.log.write_batch(bought.into_iter().chain(sold));
        }

        // Every other town, of this kingdom and then the others, the nearest first, sends what its steward
        // lists for sale, but no more than the port can ship as it arrives.
        let mut senders: Vec<(Entity, bool, &Town, u32)> = stewards
            .iter()
            .flat_map(|(office, k, towns)| towns.iter().map(move |t| (*office, *k == kingdom.0, t)))
            .filter_map(|(office, is_own, t)| Some((office, is_own, t, carters.days(t.settlement, located.0)?)))
            .collect();
        senders.sort_by_key(|&(_, is_own, _, days)| (!is_own, days));
        for (seller, is_own, town, days) in senders {
            for &(resource, _) in &by_price {
                let listed = if is_own {
                    supply.get(&resource).copied()
                } else {
                    markets.get(seller).ok().and_then(|m| m.supply.get(&resource).copied())
                };
                let room = (a_day * days).saturating_sub(on_the_way);
                let amount = listed.unwrap_or(0).min(stores.surplus(town, resource)).min(room);
                let amount = carters.crew(seller, town, true).takes(amount, false);
                let trip = Trip { office: seller, home: town, to: port_town, errand: ConvoyErrand::Export, resource, amount, origin: Origin::Overseas };
                let amount = carters.send(&mut stores, trip);
                on_the_way += amount;
                if is_own {
                    supply.entry(resource).and_modify(|n| *n -= amount);
                } else if let Ok(mut theirs) = markets.get_mut(seller) {
                    theirs.traded(resource, amount);
                }
            }
        }
    }
}
