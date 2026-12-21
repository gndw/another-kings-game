use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::{Coinage, Give, Order, Orders};
use crate::systems::{KingdomStores, KingdomTreasuries};

pub fn carting_goods(
    coinage: Res<Coinage>,
    mut orders: ResMut<Orders>,
    kingdoms: Query<&SettlementKingdom>,
    prices: Query<&ResourcePrice>,
    mut ports: Query<&mut BuildingPortHold>,
    mut trades: Query<&mut SettlementTrades>,
    mut stores: KingdomStores,
    mut treasuries: KingdomTreasuries,
    mut log: MessageWriter<ActionMessage>,
) {
    let mut exports: BTreeMap<(Entity, Entity), BTreeMap<Entity, u32>> = BTreeMap::new();
    let mut imports: BTreeMap<(Entity, Entity), (BTreeMap<Entity, u32>, u64)> = BTreeMap::new();

    let carted: Vec<(Order, u32)> = orders.0.iter().filter(|(o, n)| o.is_carted() && **n > 0).map(|(o, n)| (*o, *n)).collect();
    for (order, wanted) in carted {
        let Order { from, to, resource, give } = order;
        let (Some(giver), Some(taker)) = (stores.town(from), stores.town(to)) else { continue };
        let took = stores.withdraw(&giver, resource, wanted);
        if took == 0 {
            continue;
        }
        *exports.entry((giver.keeper, to)).or_default().entry(resource).or_default() += took;
        match give {
            Give::Export(port) => {
                if let Ok(mut hold) = ports.get_mut(port) {
                    *hold.0.entry((from, resource)).or_default() += took;
                }
                record(&mut trades, from, resource, TradeFlow::Sent { to, give }, took, 0);
            }
            _ => {
                let money = pay(&coinage, &kingdoms, &prices, &mut treasuries, &order, took);
                stores.store(&taker, resource, took);
                record(&mut trades, from, resource, TradeFlow::Sent { to, give }, took, money);
                record(&mut trades, to, resource, TradeFlow::Received { from, give }, took, money);
                let (goods, paid) = imports.entry((taker.keeper, from)).or_default();
                *goods.entry(resource).or_default() += took;
                *paid += money;
            }
        }
        if let Some(n) = orders.0.get_mut(&order) {
            *n -= took;
        }
    }

    for ((keeper, to), goods) in exports {
        if let Some(message) = ActionMessage::of(keeper, goods, |goods| Action::Exported { goods, to }) {
            log.write(message);
        }
    }
    for ((keeper, from), (goods, money)) in imports {
        if let Some(message) = ActionMessage::of(keeper, goods, |goods| Action::Imported { goods, from, money }) {
            log.write(message);
        }
    }
}

fn record(trades: &mut Query<&mut SettlementTrades>, town: Entity, resource: Entity, flow: TradeFlow, goods: u32, money: u64) {
    if let Ok(mut t) = trades.get_mut(town) {
        t.add(resource, flow, goods, money);
    }
}

fn pay(coinage: &Coinage, kingdoms: &Query<&SettlementKingdom>, prices: &Query<&ResourcePrice>, treasuries: &mut KingdomTreasuries, order: &Order, amount: u32) -> u64 {
    let (Ok(buyer), Ok(seller)) = (kingdoms.get(order.to), kingdoms.get(order.from)) else { return 0 };
    if buyer.0 == seller.0 || treasuries.of(order.from).is_none() {
        return 0;
    }

    let sum = prices.get(order.resource).map_or(0, |p| p.0) * amount as u64;
    let Some(coins) = treasuries.of(order.to).and_then(|mut t| coinage.pay(&mut t.0, sum)) else { return 0 };
    if let Some(mut treasury) = treasuries.of(order.from) {
        coinage.put(&mut treasury.0, coins);
    }
    sum
}
