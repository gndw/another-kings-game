use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::{Coinage, Give, Order, Orders};
use crate::systems::{KingdomStores, KingdomTreasuries};

pub fn shipping_goods(
    coinage: Res<Coinage>,
    mut orders: ResMut<Orders>,
    mut ports: Query<(Entity, &BuildingSettlement, &BuildingOfKind, &mut BuildingLogistics, &mut BuildingPortHold, &mut BuildingPortLanded)>,
    kinds: Query<&BuildingKindPort>,
    prices: Query<&ResourcePrice>,
    mut stores: KingdomStores,
    mut treasuries: KingdomTreasuries,
    mut trades: Query<&mut SettlementTrades>,
    mut log: MessageWriter<ActionMessage>,
) {
    let price = |r: Entity| prices.get(r).map_or(0, |p| p.0);
    let mut exported: BTreeMap<(Entity, Entity), BTreeMap<Entity, u32>> = BTreeMap::new();
    let mut imported: BTreeMap<(Entity, Entity), (BTreeMap<Entity, u32>, u64)> = BTreeMap::new();

    let own: Vec<(Order, u32)> = orders.0.iter().filter(|(o, n)| o.from == o.to && matches!(o.give, Give::Export(_)) && **n > 0).map(|(o, n)| (*o, *n)).collect();
    for (order, wanted) in own {
        let Give::Export(port) = order.give else { continue };
        let Ok((.., logistics, mut hold, _)) = ports.get_mut(port) else { continue };
        let Some(town) = stores.town(order.from) else { continue };
        let took = stores.withdraw(&town, order.resource, wanted.min(hold.room(logistics.capacity)));
        if took == 0 {
            continue;
        }
        *hold.0.entry((order.from, order.resource)).or_default() += took;
        *exported.entry((town.keeper, order.to)).or_default().entry(order.resource).or_default() += took;
        if let Ok(mut t) = trades.get_mut(order.from) {
            t.add(order.resource, TradeFlow::Sent { to: order.to, give: order.give }, took, 0);
        }
        if let Some(n) = orders.0.get_mut(&order) {
            *n -= took;
        }
    }

    let bought: Vec<(Order, u32)> = orders.0.iter().filter(|(o, n)| matches!(o.give, Give::Overseas(_)) && **n > 0).map(|(o, n)| (*o, *n)).collect();
    for (order, wanted) in bought {
        let Give::Overseas(port) = order.give else { continue };
        let Ok((_, _, of_kind, mut logistics, _, mut landed)) = ports.get_mut(port) else { continue };
        let Some(buyer) = stores.town(order.to) else { continue };
        let cost = (price(order.resource) as f64 * kinds.get(of_kind.0).map_or(1.0, |k| k.sells_at) as f64).ceil() as u64;
        let Some(mut treasury) = treasuries.of(order.to) else { continue };
        let affordable = if cost == 0 { u32::MAX } else { (coinage.worth(&treasury.0) / cost).min(u32::MAX as u64) as u32 };
        let amount = wanted.min(logistics.left()).min(affordable);
        if amount == 0 {
            continue;
        }
        let money = cost * amount as u64;
        if coinage.pay(&mut treasury.0, money).is_none() {
            continue;
        }
        logistics.used += amount;
        if order.to == order.from {
            stores.store(&buyer, order.resource, amount);
        } else {
            *landed.0.entry((order.to, order.resource)).or_default() += amount;
        }
        let (goods, paid) = imported.entry((buyer.keeper, order.from)).or_default();
        *goods.entry(order.resource).or_default() += amount;
        *paid += money;
        if let Ok(mut t) = trades.get_mut(order.to) {
            t.add(order.resource, TradeFlow::Received { from: order.from, give: order.give }, amount, money);
        }
        if let Some(n) = orders.0.get_mut(&order) {
            *n -= amount;
        }
    }

    for (port, at, of_kind, mut logistics, mut hold, _) in &mut ports {
        let total = hold.total();
        if total == 0 {
            continue;
        }
        let buys_at = kinds.get(of_kind.0).map_or(0.0, |k| k.buys_at) as f64;
        let share = (logistics.left() as f64 / total as f64).min(1.0);
        let mut left = logistics.left();
        let mut sold: BTreeMap<Entity, u32> = BTreeMap::new();
        let mut earned = 0;
        for (&(from, good), amount) in hold.0.iter_mut() {
            let n = ((*amount as f64 * share).ceil() as u32).min(*amount).min(left);
            if n == 0 {
                continue;
            }
            *amount -= n;
            left -= n;
            *sold.entry(good).or_default() += n;
            let money = (price(good) as f64 * n as f64 * buys_at).floor() as u64;
            if let Some(mut treasury) = treasuries.of(from) {
                coinage.put(&mut treasury.0, coinage.coins(money));
                earned += money;
                if let Ok(mut t) = trades.get_mut(from) {
                    t.add(good, TradeFlow::Sent { to: at.0, give: Give::Export(port) }, 0, money);
                }
            }
        }
        hold.0.retain(|_, n| *n > 0);
        logistics.used += sold.values().sum::<u32>();
        if let Some(message) = ActionMessage::of(port, sold, |goods| Action::Shipped { goods, money: earned }) {
            log.write(message);
        }
    }

    for ((keeper, to), goods) in exported {
        if let Some(message) = ActionMessage::of(keeper, goods, |goods| Action::Exported { goods, to }) {
            log.write(message);
        }
    }
    for ((keeper, from), (goods, money)) in imported {
        if let Some(message) = ActionMessage::of(keeper, goods, |goods| Action::Imported { goods, from, money }) {
            log.write(message);
        }
    }
}
