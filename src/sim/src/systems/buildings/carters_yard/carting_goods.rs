use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::{Coinage, Give, Order, Orders, Routes};
use crate::systems::{KingdomStores, KingdomTreasuries};

type Exports = BTreeMap<(Entity, Entity), BTreeMap<Entity, u32>>;

type Imports = BTreeMap<(Entity, Entity), (BTreeMap<Entity, u32>, u64)>;

type Ports<'w, 's> = Query<'w, 's, (&'static mut BuildingPortHold, &'static mut BuildingPortLanded)>;

pub fn carting_goods(
    routes: Res<Routes>,
    coinage: Res<Coinage>,
    mut orders: ResMut<Orders>,
    mut wagons: Query<(&WagonYard, &WagonHome, &WagonCapacity, &mut WagonCargo, &mut WagonTrip, &mut WagonLegs)>,
    yards: Query<(&BuildingStaff, &BuildingEnabled)>,
    kingdoms: Query<&SettlementKingdom>,
    prices: Query<&ResourcePrice>,
    mut ports: Ports,
    mut trades: Query<&mut SettlementTrades>,
    mut stores: KingdomStores,
    mut treasuries: KingdomTreasuries,
    mut log: MessageWriter<ActionMessage>,
) {
    let mut exports = Exports::new();
    let mut imports = Imports::new();

    for (_, home, capacity, mut cargo, mut trip, mut legs) in &mut wagons {
        let arrived = match &mut *trip {
            WagonTrip::Home => continue,
            WagonTrip::Out { day, days, .. } | WagonTrip::Back { day, days, .. } => {
                *day += 1;
                *day >= *days
            }
        };
        if !arrived {
            continue;
        }
        let mut deliver = |town: Entity, cargo: &mut WagonCargo| {
            let Some(at) = stores.town(town) else { return };
            for load in std::mem::take(&mut cargo.0) {
                let Order { from, to, resource, give } = load.order;
                if to != town {
                    if town == home.0 {
                        stores.store(&at, resource, load.amount);
                    } else {
                        cargo.0.push(load);
                    }
                    continue;
                }
                match give {
                    Give::Export(port) => {
                        if let Ok((mut hold, _)) = ports.get_mut(port) {
                            *hold.0.entry((from, resource)).or_default() += load.amount;
                        }
                        record(&mut trades, from, resource, TradeFlow::Sent { to, give }, load.amount, 0);
                    }
                    Give::Landed(_) => {
                        stores.store(&at, resource, load.amount);
                        imports.entry((at.keeper, from)).or_default().0.entry(resource).and_modify(|n| *n += load.amount).or_insert(load.amount);
                    }
                    _ => {
                        let money = pay(&coinage, &kingdoms, &prices, &mut treasuries, &load);
                        stores.store(&at, resource, load.amount);
                        record(&mut trades, from, resource, TradeFlow::Sent { to, give }, load.amount, money);
                        record(&mut trades, to, resource, TradeFlow::Received { from, give }, load.amount, money);
                        let (goods, paid) = imports.entry((at.keeper, from)).or_default();
                        *goods.entry(resource).or_default() += load.amount;
                        *paid += money;
                    }
                }
            }
        };
        match std::mem::take(&mut *trip) {
            WagonTrip::Out { to, days, loaded, fetch, .. } => {
                deliver(to, &mut cargo);
                legs.push(WagonLeg { from: home.0, to, loaded });
                load(&mut stores, &mut ports, &mut orders, &mut exports, to, home.0, &mut cargo, capacity.0, &fetch);
                *trip = WagonTrip::Back { from: to, day: 0, days, loaded: cargo.total() };
            }
            WagonTrip::Back { from, loaded, .. } => {
                deliver(home.0, &mut cargo);
                legs.push(WagonLeg { from, to: home.0, loaded });
                *trip = WagonTrip::Home;
            }
            WagonTrip::Home => {}
        }
    }

    let mut free: BTreeMap<Entity, u32> = BTreeMap::new();
    let mut out: BTreeMap<Entity, u32> = BTreeMap::new();
    for (yard, _, _, _, trip, _) in &wagons {
        *free.entry(yard.0).or_default() += 1;
        *out.entry(yard.0).or_default() += !matches!(trip, WagonTrip::Home) as u32;
    }
    for (yard, wagons) in free.iter_mut() {
        let usable = yards.get(*yard).map_or(0, |(staff, on)| if on.0 { (*wagons as f32 * staff.share()).floor() as u32 } else { 0 });
        *wagons = usable.saturating_sub(out[yard]);
    }

    for (yard, home, capacity, mut cargo, mut trip, _) in &mut wagons {
        if !matches!(*trip, WagonTrip::Home) || free.get(&yard.0).is_none_or(|&n| n == 0) {
            continue;
        }
        let Some((to, days)) = best_trip(&routes, &stores, &ports, &orders, home.0, capacity.0) else { continue };
        let loaded = load(&mut stores, &mut ports, &mut orders, &mut exports, home.0, to, &mut cargo, capacity.0, &[]);
        let fetch = plan_fetch(&stores, &ports, &mut orders, to, home.0, capacity.0);
        *trip = WagonTrip::Out { to, day: 0, days, loaded, fetch };
        *free.get_mut(&yard.0).expect("checked above") -= 1;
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

fn available(stores: &KingdomStores, ports: &Ports, order: &Order) -> u32 {
    match order.give {
        Give::Landed(port) => ports.get(port).map_or(0, |(_, landed)| landed.get(order.to, order.resource)),
        _ => stores.town(order.from).map_or(0, |t| stores.held(&t, order.resource)),
    }
}

fn best_trip(routes: &Routes, stores: &KingdomStores, ports: &Ports, orders: &Orders, home: Entity, capacity: u32) -> Option<(Entity, u32)> {
    #[derive(Default)]
    struct Trip {
        there: u32,
        back: u32,
        needed: u32,
        ordered: u32,
    }
    let mut trips: BTreeMap<Entity, Trip> = BTreeMap::new();
    for (order, &amount) in orders.0.iter().filter(|(o, n)| o.is_carted() && **n > 0) {
        let (other, leaving) = match (order.from == home, order.to == home) {
            (true, _) => (order.to, true),
            (_, true) => (order.from, false),
            _ => continue,
        };
        let trip = trips.entry(other).or_default();
        let can = amount.min(available(stores, ports, order));
        if leaving { trip.there += can } else { trip.back += can }
        if !matches!(order.give, Give::Export(_)) {
            trip.needed += can;
            trip.ordered += amount;
        }
    }

    trips
        .into_iter()
        .filter_map(|(other, t)| {
            let days = routes.days(home, other)?.max(1);
            let carried = t.there.min(capacity) + t.back.min(capacity);
            let worth = carried * 2 >= capacity || (t.needed > 0 && t.needed >= t.ordered);
            worth.then_some((carried, other, days))
        })
        .max_by_key(|&(carried, ..)| carried)
        .map(|(_, other, days)| (other, days))
}

fn load(
    stores: &mut KingdomStores,
    ports: &mut Ports,
    orders: &mut Orders,
    exports: &mut Exports,
    town: Entity,
    to: Entity,
    cargo: &mut WagonCargo,
    capacity: u32,
    fetch: &[(Order, u32)],
) -> u32 {
    let Some(at) = stores.town(town) else { return cargo.total() };
    let mut take = |stores: &mut KingdomStores, ports: &mut Ports, order: Order, wanted: u32, cargo: &mut WagonCargo| -> u32 {
        let room = capacity.saturating_sub(cargo.total());
        let amount = wanted.min(room);
        let took = match order.give {
            Give::Landed(port) => ports.get_mut(port).map_or(0, |(_, mut landed)| landed.take(order.to, order.resource, amount)),
            _ => stores.withdraw(&at, order.resource, amount),
        };
        if took > 0 {
            cargo.0.push(WagonLoad { order, amount: took });
            if !matches!(order.give, Give::Landed(_)) {
                *exports.entry((at.keeper, to)).or_default().entry(order.resource).or_default() += took;
            }
        }
        took
    };

    for &(order, amount) in fetch {
        take(stores, ports, order, amount, cargo);
    }

    let mut owing: Vec<(Order, u32)> = orders.0.iter().filter(|(o, n)| o.is_carted() && o.from == town && o.to == to && **n > 0).map(|(o, n)| (*o, *n)).collect();
    owing.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
    for (order, wanted) in owing {
        let took = take(stores, ports, order, wanted, cargo);
        if let Some(n) = orders.0.get_mut(&order) {
            *n -= took;
        }
    }
    cargo.total()
}

fn plan_fetch(stores: &KingdomStores, ports: &Ports, orders: &mut Orders, there: Entity, to: Entity, capacity: u32) -> Vec<(Order, u32)> {
    let mut owing: Vec<(Order, u32)> = orders.0.iter().filter(|(o, n)| o.is_carted() && o.from == there && o.to == to && **n > 0).map(|(o, n)| (*o, *n)).collect();
    owing.sort_by_key(|&(_, n)| std::cmp::Reverse(n));

    let mut room = capacity;
    let mut left: BTreeMap<(Give, Entity), u32> = BTreeMap::new();
    let mut fetch = Vec::new();
    for (order, wanted) in owing {
        let pile = match order.give {
            Give::Landed(port) => (Give::Landed(port), order.resource),
            _ => (Give::Kingdom, order.resource),
        };
        let left = left.entry(pile).or_insert_with(|| available(stores, ports, &order));
        let amount = wanted.min(room).min(*left);
        if amount == 0 {
            continue;
        }
        *left -= amount;
        room -= amount;
        if let Some(n) = orders.0.get_mut(&order) {
            *n -= amount;
        }
        fetch.push((order, amount));
    }
    fetch
}

fn record(trades: &mut Query<&mut SettlementTrades>, town: Entity, resource: Entity, flow: TradeFlow, goods: u32, money: u64) {
    if let Ok(mut t) = trades.get_mut(town) {
        t.add(resource, flow, goods, money);
    }
}

fn pay(coinage: &Coinage, kingdoms: &Query<&SettlementKingdom>, prices: &Query<&ResourcePrice>, treasuries: &mut KingdomTreasuries, load: &WagonLoad) -> u64 {
    let Order { from, to, resource, .. } = load.order;
    let (Ok(buyer), Ok(seller)) = (kingdoms.get(to), kingdoms.get(from)) else { return 0 };
    if buyer.0 == seller.0 || treasuries.of(from).is_none() {
        return 0;
    }

    let sum = prices.get(resource).map_or(0, |p| p.0) * load.amount as u64;
    let Some(coins) = treasuries.of(to).and_then(|mut t| coinage.pay(&mut t.0, sum)) else { return 0 };
    if let Some(mut treasury) = treasuries.of(from) {
        coinage.put(&mut treasury.0, coins);
    }
    sum
}
