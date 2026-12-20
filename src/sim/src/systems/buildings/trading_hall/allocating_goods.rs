use std::collections::{BTreeMap, BTreeSet};

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::resources::{Coinage, Give, Order, Orders, Routes};
use crate::systems::{HarvestDays, KingdomStores, KingdomTreasuries, TownStock};

const ORDER_DAYS: u32 = 5;

#[derive(Debug, Clone, Copy)]
struct Port {
    port: Entity,
    town: Entity,
    sells_at: f32,
}

#[derive(Debug, Clone, Default)]
struct Spare {
    blocks: Vec<u32>,
    shared: u32,
}

impl Spare {
    fn at(&mut self, place: StockPlace) -> &mut u32 {
        match place {
            StockPlace::Block(i) => &mut self.blocks[i],
            StockPlace::Shared => &mut self.shared,
        }
    }
}

pub fn allocating_goods(
    routes: Res<Routes>,
    coinage: Res<Coinage>,
    harvests: HarvestDays,
    stock: TownStock,
    settlements: Query<Entity, With<SettlementBuildings>>,
    needs: Query<&BuildingNeeds>,
    wagons: Query<(&WagonCargo, &WagonTrip)>,
    ports: Query<(Entity, &BuildingSettlement, &BuildingOfKind, &BuildingLogistics, &BuildingPortHold, &BuildingPortLanded)>,
    port_kinds: Query<&BuildingKindPort>,
    prices: Query<&ResourcePrice>,
    stores: KingdomStores,
    mut treasuries: KingdomTreasuries,
    mut outcomes: Query<&mut SettlementStockOutcomes>,
    mut orders: ResMut<Orders>,
) {
    let (until_harvest, _) = harvests.until();
    let towns: Vec<_> = settlements.iter().filter_map(|s| stores.town(s)).collect();
    let need = |town: &crate::systems::Town, r: Entity| needs.get(town.keeper).ok().and_then(|n| n.total().get(&r).copied()).unwrap_or(0);
    let price = |r: Entity| prices.get(r).map_or(0, |p| p.0);

    let mut incoming: BTreeMap<(Entity, Entity), u32> = BTreeMap::new();
    let mut promised: BTreeMap<(Entity, Entity), u32> = BTreeMap::new();
    let mut fetching: BTreeMap<Order, u32> = BTreeMap::new();
    let mut to_port: BTreeMap<Entity, u32> = BTreeMap::new();
    for (cargo, trip) in &wagons {
        for load in &cargo.0 {
            match load.order.give {
                Give::Export(port) => *to_port.entry(port).or_default() += load.amount,
                _ => *incoming.entry((load.order.to, load.order.resource)).or_default() += load.amount,
            }
        }
        let WagonTrip::Out { fetch, .. } = trip else { continue };
        for &(order, n) in fetch {
            *fetching.entry(order).or_default() += n;
            match order.give {
                Give::Landed(_) => continue,
                Give::Export(port) => *to_port.entry(port).or_default() += n,
                _ => *incoming.entry((order.to, order.resource)).or_default() += n,
            }
            *promised.entry((order.from, order.resource)).or_default() += n;
        }
    }
    let mut port_at: BTreeMap<Entity, Port> = BTreeMap::new();
    let mut port_room: BTreeMap<Entity, u32> = BTreeMap::new();
    for (port, at, of_kind, logistics, hold, landed) in &ports {
        let here = Port { port, town: at.0, sells_at: port_kinds.get(of_kind.0).map_or(1.0, |k| k.sells_at) };
        port_at.entry(at.0).and_modify(|p| if port < p.port { *p = here }).or_insert(here);
        port_room.insert(port, hold.room(logistics.capacity).saturating_sub(to_port.get(&port).copied().unwrap_or(0)));
        for (&(buyer, r), &n) in &landed.0 {
            *incoming.entry((buyer, r)).or_default() += n;
        }
    }
    let reaches = |from: Entity, to: Entity| from == to || routes.days(from, to).is_some();
    let import_status = |to: Entity, link: TradeLink, r: Entity| -> TradeShortfall {
        if !stock.trades(to) {
            return TradeShortfall::NoTradingHall;
        }
        match link {
            TradeLink::Town(from) => match () {
                _ if stock.plan(from, r).and_then(|p| p.exports_from(to)).is_none() => TradeShortfall::Waiting,
                _ if !stock.trades(from) => TradeShortfall::NoTradingHall,
                _ if !stock.partners(from, to) => TradeShortfall::NoPact,
                _ if routes.days(from, to).is_none() => TradeShortfall::NoRoute,
                _ => TradeShortfall::None,
            },
            TradeLink::Port(at) => match port_at.get(&at) {
                None => TradeShortfall::NoPort,
                Some(p) if !reaches(to, p.town) => TradeShortfall::NoRoute,
                Some(_) => TradeShortfall::None,
            },
        }
    };

    let mut results: BTreeMap<(Entity, Entity), StockOutcome> = BTreeMap::new();
    let mut spare: BTreeMap<(Entity, Entity), Spare> = BTreeMap::new();
    let mut requests: Vec<(Entity, Entity, usize, u32)> = Vec::new();
    for town in &towns {
        for r in stock.resources(town.settlement) {
            let Some(plan) = stock.plan(town.settlement, r) else { continue };
            let n = need(town, r);
            let key = (town.settlement, r);
            let sizes = plan.sizes(n, until_harvest.get(&r).copied().unwrap_or(0));
            let held = stores.held(town, r).saturating_sub(promised.get(&key).copied().unwrap_or(0));
            let (fills, shared) = StockPlan::fills(&sizes, held);
            let (expected, _) = StockPlan::fills(&sizes, held + incoming.get(&key).copied().unwrap_or(0));
            let mut outcome = StockOutcome { blocks: Vec::new(), shared, shared_exports: Vec::new() };
            for (i, block) in plan.blocks.iter().enumerate() {
                let wanted = sizes[i] - expected[i];
                if stock.trades(town.settlement) && !block.imports.is_empty() && wanted > 0 && wanted >= (n * ORDER_DAYS).max(1) {
                    requests.push((town.settlement, r, i, wanted));
                }
                let imports = block.imports.iter().map(|&l| LinkOutcome { today: 0, short: import_status(town.settlement, l, r) }).collect();
                outcome.blocks.push(BlockOutcome { size: sizes[i], fill: fills[i], wanted, ordered: 0, imports, exports: Vec::new() });
            }
            spare.insert(key, Spare { blocks: fills, shared });
            results.insert(key, outcome);
        }
    }

    let mut budgets: BTreeMap<Entity, u64> = BTreeMap::new();
    let mut budget = |treasuries: &mut KingdomTreasuries, town: Entity| -> Option<(Entity, u64)> {
        let kingdom = stock.kingdom(town)?;
        let left = *budgets.entry(kingdom).or_insert_with(|| treasuries.of(town).map_or(0, |t| coinage.worth(&t.0)));
        Some((kingdom, left))
    };
    let mut spent: BTreeMap<Entity, u64> = BTreeMap::new();

    let mut ordered: BTreeMap<Order, u32> = BTreeMap::new();
    let mut gave: BTreeMap<(Entity, Entity, Entity), (u32, bool)> = BTreeMap::new();
    let mut asked: BTreeSet<(Entity, Entity, Entity)> = BTreeSet::new();
    for (to, r, i, wanted) in requests {
        let Some(plan) = stock.plan(to, r) else { continue };
        let mut left = wanted;
        let mut links = Vec::new();
        for &link in &plan.blocks[i].imports {
            let mut out = LinkOutcome { today: 0, short: import_status(to, link, r) };
            if out.short != TradeShortfall::None || left == 0 {
                links.push(out);
                continue;
            }
            match link {
                TradeLink::Town(from) => {
                    let Some(place) = stock.plan(from, r).and_then(|p| p.exports_from(to)) else {
                        links.push(out);
                        continue;
                    };
                    asked.insert((from, to, r));
                    let avail = spare.get_mut(&(from, r)).map_or(0, |s| *s.at(place));
                    let mut amount = left.min(avail);
                    let foreign = stock.kingdom(from) != stock.kingdom(to);
                    let mut unpaid = false;
                    if foreign && amount > 0 && price(r) > 0 {
                        match budget(&mut treasuries, to) {
                            Some((kingdom, money)) => {
                                let money = money.saturating_sub(spent.get(&kingdom).copied().unwrap_or(0));
                                let affordable = (money / price(r)).min(u32::MAX as u64) as u32;
                                unpaid = affordable < amount;
                                amount = amount.min(affordable);
                                *spent.entry(kingdom).or_default() += amount as u64 * price(r);
                            }
                            None => amount = 0,
                        }
                    }
                    if amount > 0 {
                        if let Some(s) = spare.get_mut(&(from, r)) {
                            *s.at(place) -= amount;
                        }
                        let give = if foreign { Give::Sell } else { Give::Supply };
                        *ordered.entry(Order { from, to, resource: r, give }).or_default() += amount;
                        left -= amount;
                    }
                    let g = gave.entry((from, to, r)).or_default();
                    g.0 += amount;
                    g.1 |= unpaid;
                    out.today = amount;
                    out.short = match () {
                        _ if amount > 0 => TradeShortfall::None,
                        _ if unpaid => TradeShortfall::CantPay,
                        _ => TradeShortfall::NoSurplus,
                    };
                }
                TradeLink::Port(at) => {
                    let (Some(port), Some((kingdom, money))) = (port_at.get(&at).copied(), budget(&mut treasuries, to)) else {
                        links.push(out);
                        continue;
                    };
                    let money = money.saturating_sub(spent.get(&kingdom).copied().unwrap_or(0));
                    let cost = (price(r) as f64 * port.sells_at as f64).ceil() as u64;
                    let affordable = if cost == 0 { u32::MAX } else { (money / cost).min(u32::MAX as u64) as u32 };
                    let amount = left.min(affordable);
                    if amount > 0 {
                        *spent.entry(kingdom).or_default() += amount as u64 * cost;
                        *ordered.entry(Order { from: port.town, to, resource: r, give: Give::Overseas(port.port) }).or_default() += amount;
                        left -= amount;
                    }
                    out.today = amount;
                    out.short = if amount > 0 { TradeShortfall::None } else { TradeShortfall::CantPay };
                }
            }
            links.push(out);
        }
        if let Some(block) = results.get_mut(&(to, r)).and_then(|o| o.blocks.get_mut(i)) {
            block.ordered = wanted - left;
            block.imports = links;
        }
    }

    for town in &towns {
        let from = town.settlement;
        let trades = stock.trades(from);
        for r in stock.resources(from) {
            let Some(plan) = stock.plan(from, r) else { continue };
            let places = (0..plan.blocks.len()).map(StockPlace::Block).chain(std::iter::once(StockPlace::Shared));
            for place in places {
                let mut list = Vec::new();
                for &link in plan.exports(place) {
                    let out = match link {
                        TradeLink::Town(to) => {
                            let (given, unpaid) = gave.get(&(from, to, r)).copied().unwrap_or_default();
                            let short = match () {
                                _ if !trades => TradeShortfall::NoTradingHall,
                                _ if given > 0 => TradeShortfall::None,
                                _ if !stock.plan(to, r).is_some_and(|p| p.imports_from(from)) => TradeShortfall::Waiting,
                                _ if !stock.trades(to) => TradeShortfall::NoTradingHall,
                                _ if !stock.partners(from, to) => TradeShortfall::NoPact,
                                _ if routes.days(from, to).is_none() => TradeShortfall::NoRoute,
                                _ if !asked.contains(&(from, to, r)) => TradeShortfall::NotShort,
                                _ if unpaid => TradeShortfall::CantPay,
                                _ => TradeShortfall::NoSurplus,
                            };
                            LinkOutcome { today: given, short }
                        }
                        TradeLink::Port(at) => match port_at.get(&at).copied() {
                            None => LinkOutcome { today: 0, short: TradeShortfall::NoPort },
                            Some(p) if !reaches(from, p.town) => LinkOutcome { today: 0, short: TradeShortfall::NoRoute },
                            Some(_) if !trades => LinkOutcome { today: 0, short: TradeShortfall::NoTradingHall },
                            Some(port) => {
                                let free = port_room.get(&port.port).copied().unwrap_or(0);
                                let avail = spare.get_mut(&(from, r)).map_or(0, |s| *s.at(place));
                                let amount = free.min(avail);
                                if amount > 0 {
                                    *ordered.entry(Order { from, to: port.town, resource: r, give: Give::Export(port.port) }).or_default() += amount;
                                    *port_room.entry(port.port).or_default() -= amount;
                                    if let Some(s) = spare.get_mut(&(from, r)) {
                                        *s.at(place) -= amount;
                                    }
                                }
                                let short = match () {
                                    _ if amount > 0 => TradeShortfall::None,
                                    _ if free == 0 => TradeShortfall::PortFull,
                                    _ => TradeShortfall::NoSurplus,
                                };
                                LinkOutcome { today: amount, short }
                            }
                        },
                    };
                    list.push(out);
                }
                let Some(outcome) = results.get_mut(&(from, r)) else { continue };
                match place {
                    StockPlace::Block(i) => outcome.blocks[i].exports = list,
                    StockPlace::Shared => outcome.shared_exports = list,
                }
            }
        }
    }

    for (port, at, _, _, _, landed) in &ports {
        for (&(buyer, r), &n) in landed.0.iter().filter(|((buyer, _), _)| *buyer != at.0) {
            let order = Order { from: at.0, to: buyer, resource: r, give: Give::Landed(port) };
            let waiting = n.saturating_sub(fetching.get(&order).copied().unwrap_or(0));
            if waiting > 0 {
                ordered.insert(order, waiting);
            }
        }
    }

    for town in &towns {
        let Ok(mut outcome) = outcomes.get_mut(town.settlement) else { continue };
        outcome.0 = results.iter().filter(|((t, _), _)| *t == town.settlement).map(|(&(_, r), o)| (r, o.clone())).collect();
    }
    orders.0 = ordered;
}
