use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::resources::{Coinage, Give, Order, Orders, Routes};
use crate::systems::{HarvestDays, KingdomStores, KingdomTreasuries, TownRules};

const ORDER_DAYS: u32 = 5;

#[derive(Debug, Clone)]
struct Request {
    wanted: u32,
    ordered: u32,
    unpaid: bool,
    sources: Vec<Entity>,
    ports: Vec<Entity>,
}

impl Request {
    fn left(&self) -> u32 {
        self.wanted.saturating_sub(self.ordered)
    }
}

#[derive(Debug, Clone, Copy)]
struct Port {
    port: Entity,
    town: Entity,
    sells_at: f32,
}

pub fn allocating_goods(
    routes: Res<Routes>,
    coinage: Res<Coinage>,
    harvests: HarvestDays,
    rules: TownRules,
    settlements: Query<Entity, With<SettlementBuildings>>,
    needs: Query<&BuildingNeeds>,
    wagons: Query<(&WagonCargo, &WagonTrip)>,
    ports: Query<(Entity, &BuildingSettlement, &BuildingOfKind, &BuildingLogistics, &BuildingPortHold, &BuildingPortLanded)>,
    port_kinds: Query<&BuildingKindPort>,
    prices: Query<&ResourcePrice>,
    stores: KingdomStores,
    mut treasuries: KingdomTreasuries,
    mut outcomes: Query<&mut SettlementRuleOutcomes>,
    mut orders: ResMut<Orders>,
) {
    let (until_harvest, _) = harvests.until();
    let towns: Vec<_> = settlements.iter().filter_map(|s| stores.town(s)).collect();
    let need = |town: &crate::systems::Town, r: Entity| needs.get(town.keeper).ok().and_then(|n| n.total().get(&r).copied()).unwrap_or(0);
    let target = |need: u32, days: u32, r: Entity| need * (days + until_harvest.get(&r).copied().unwrap_or(0));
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
    let takes = |to: Entity, from: Entity, give: Give| {
        let same = rules.kingdom(to).is_some() && rules.kingdom(to) == rules.kingdom(from);
        let fits = match give {
            Give::Supply => same,
            Give::Sell => !same && rules.partners(from, to),
            _ => false,
        };
        fits && to != from && routes.days(from, to).is_some()
    };

    let mut requests: BTreeMap<(Entity, Entity), Request> = BTreeMap::new();
    for town in &towns {
        if !rules.trades(town.settlement) {
            continue;
        }
        for r in rules.resources(town.settlement) {
            let n = need(town, r);
            let key = (town.settlement, r);
            let avail = (stores.held(town, r) + incoming.get(&key).copied().unwrap_or(0)).saturating_sub(promised.get(&key).copied().unwrap_or(0));
            let mut wanted = 0;
            let (mut sources, mut at): (Vec<Entity>, Vec<Entity>) = (Vec::new(), Vec::new());
            for rule in rules.of(town.settlement, r) {
                let StockRule::Reserve { days, import_from, buy_from, buy_at } = rule else { continue };
                if import_from.is_empty() && buy_from.is_empty() && buy_at.is_empty() {
                    continue;
                }
                wanted = wanted.max(target(n, *days, r).saturating_sub(avail));
                for &t in import_from.iter().chain(buy_from) {
                    if !sources.contains(&t) {
                        sources.push(t);
                    }
                }
                for &t in buy_at {
                    if !at.contains(&t) {
                        at.push(t);
                    }
                }
            }
            if wanted > 0 && wanted >= n * ORDER_DAYS {
                requests.insert(key, Request { wanted, ordered: 0, unpaid: false, sources, ports: at });
            }
        }
    }

    let mut budgets: BTreeMap<Entity, u64> = BTreeMap::new();
    let mut budget = |treasuries: &mut KingdomTreasuries, town: Entity| -> Option<(Entity, u64)> {
        let kingdom = rules.kingdom(town)?;
        let left = *budgets.entry(kingdom).or_insert_with(|| treasuries.of(town).map_or(0, |t| coinage.worth(&t.0)));
        Some((kingdom, left))
    };
    let mut spent: BTreeMap<Entity, u64> = BTreeMap::new();

    let mut ordered: BTreeMap<Order, u32> = BTreeMap::new();
    let mut gave: BTreeMap<(Entity, Entity, usize), (u32, bool)> = BTreeMap::new();
    let rounds = requests.values().map(|q| q.sources.len()).max().unwrap_or(0);
    for round in 0..rounds {
        for town in &towns {
            if !rules.trades(town.settlement) {
                continue;
            }
            for r in rules.resources(town.settlement) {
                let n = need(town, r);
                let key = (town.settlement, r);
                let mut left = stores.held(town, r).saturating_sub(promised.get(&key).copied().unwrap_or(0));
                let mut claimed = 0;
                for (i, rule) in rules.of(town.settlement, r).iter().enumerate() {
                    let (targets, give) = match rule {
                        StockRule::Reserve { days, .. } => {
                            let claim = left.min(target(n, *days, r).saturating_sub(claimed));
                            left -= claim;
                            claimed += claim;
                            continue;
                        }
                        StockRule::Export(_) => continue,
                        StockRule::SupplyTown(targets) => (targets, Give::Supply),
                        StockRule::SellToTown(targets) => (targets, Give::Sell),
                    };
                    let gift = gave.entry((town.settlement, r, i)).or_default();
                    left = left.saturating_sub(gift.0);
                    for &to in targets {
                        if left == 0 {
                            break;
                        }
                        if !takes(to, town.settlement, give) {
                            continue;
                        }
                        let Some(request) = requests.get_mut(&(to, r)) else { continue };
                        if request.sources.iter().position(|&s| s == town.settlement) != Some(round) {
                            continue;
                        }
                        let mut amount = left.min(request.left());
                        if give == Give::Sell && amount > 0 && price(r) > 0 {
                            let Some((kingdom, money)) = budget(&mut treasuries, to) else { continue };
                            let money = money.saturating_sub(spent.get(&kingdom).copied().unwrap_or(0));
                            let affordable = (money / price(r)).min(u32::MAX as u64) as u32;
                            if affordable < amount {
                                request.unpaid = true;
                                gift.1 = true;
                            }
                            amount = amount.min(affordable);
                            *spent.entry(kingdom).or_default() += amount as u64 * price(r);
                        }
                        if amount == 0 {
                            continue;
                        }
                        *ordered.entry(Order { from: town.settlement, to, resource: r, give }).or_default() += amount;
                        request.ordered += amount;
                        left -= amount;
                        gift.0 += amount;
                    }
                }
            }
        }
    }

    let mut results: BTreeMap<(Entity, Entity), Vec<RuleOutcome>> = BTreeMap::new();
    for town in &towns {
        let trades = rules.trades(town.settlement);
        for r in rules.resources(town.settlement) {
            let n = need(town, r);
            let key = (town.settlement, r);
            let mut left = stores.held(town, r).saturating_sub(promised.get(&key).copied().unwrap_or(0));
            let mut claimed = 0;
            let mut list = Vec::new();
            for (i, rule) in rules.of(town.settlement, r).iter().enumerate() {
                match rule {
                    StockRule::Reserve { days, .. } => {
                        let wanted = target(n, *days, r);
                        let claim = left.min(wanted.saturating_sub(claimed));
                        left -= claim;
                        claimed += claim;
                        list.push(RuleOutcome { wanted, met: claimed.min(wanted), ..Default::default() });
                    }
                    StockRule::Export(at) => {
                        let (mut room, mut sent, mut in_reach) = (0, 0, false);
                        for &place in at {
                            let Some(port) = port_at.get(&place).copied().filter(|p| reaches(town.settlement, p.town)) else { continue };
                            in_reach = true;
                            let free = port_room.get(&port.port).copied().unwrap_or(0);
                            room += free;
                            let amount = if trades { left.min(free) } else { 0 };
                            if amount > 0 {
                                *ordered.entry(Order { from: town.settlement, to: port.town, resource: r, give: Give::Export(port.port) }).or_default() += amount;
                                *port_room.entry(port.port).or_default() -= amount;
                                left -= amount;
                                sent += amount;
                            }
                        }
                        let short = match () {
                            _ if !trades => TradeShortfall::NoTradingHall,
                            _ if sent > 0 => TradeShortfall::None,
                            _ if at.is_empty() => TradeShortfall::NoTowns,
                            _ if !in_reach => TradeShortfall::NoPort,
                            _ if room == 0 => TradeShortfall::PortFull,
                            _ => TradeShortfall::NoSurplus,
                        };
                        list.push(RuleOutcome { wanted: room, met: sent, short, ..Default::default() });
                    }
                    StockRule::SupplyTown(targets) | StockRule::SellToTown(targets) => {
                        let give = if matches!(rule, StockRule::SupplyTown(_)) { Give::Supply } else { Give::Sell };
                        let (given, unpaid) = gave.get(&(town.settlement, r, i)).copied().unwrap_or_default();
                        left = left.saturating_sub(given);
                        let asking: Vec<&Request> = targets
                            .iter()
                            .filter(|&&to| takes(to, town.settlement, give))
                            .filter_map(|&to| requests.get(&(to, r)))
                            .filter(|q| q.sources.contains(&town.settlement))
                            .collect();
                        let wanted = given + asking.iter().map(|q| q.left()).sum::<u32>();
                        let short = match () {
                            _ if !trades => TradeShortfall::NoTradingHall,
                            _ if given > 0 => TradeShortfall::None,
                            _ if targets.is_empty() => TradeShortfall::NoTowns,
                            _ if give == Give::Sell && !targets.iter().any(|&to| rules.partners(town.settlement, to)) => TradeShortfall::NoPact,
                            _ if asking.is_empty() => TradeShortfall::NobodyShort,
                            _ if unpaid => TradeShortfall::CantPay,
                            _ => TradeShortfall::NoSurplus,
                        };
                        list.push(RuleOutcome { wanted, met: given, short, ..Default::default() });
                    }
                }
            }
            results.insert(key, list);
        }
    }

    for (&(to, r), request) in requests.iter_mut() {
        if request.left() == 0 {
            continue;
        }
        let Some(port) = request.ports.iter().filter_map(|s| port_at.get(s).copied()).find(|p| reaches(to, p.town)) else { continue };
        let Some((kingdom, money)) = budget(&mut treasuries, to) else { continue };
        let money = money.saturating_sub(spent.get(&kingdom).copied().unwrap_or(0));
        let cost = (price(r) as f64 * port.sells_at as f64).ceil() as u64;
        let affordable = if cost == 0 { u32::MAX } else { (money / cost).min(u32::MAX as u64) as u32 };
        let amount = request.left().min(affordable);
        request.unpaid |= amount < request.left();
        if amount == 0 {
            continue;
        }
        *spent.entry(kingdom).or_default() += amount as u64 * cost;
        *ordered.entry(Order { from: port.town, to, resource: r, give: Give::Overseas(port.port) }).or_default() += amount;
        request.ordered += amount;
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

    for (&(town, r), list) in results.iter_mut() {
        let request = requests.get(&(town, r));
        let incoming = incoming.get(&(town, r)).copied().unwrap_or(0);
        for (outcome, rule) in list.iter_mut().zip(rules.of(town, r)) {
            let StockRule::Reserve { import_from, buy_from, buy_at, .. } = rule else { continue };
            outcome.incoming = incoming;
            outcome.ordered = request.map_or(0, |q| q.ordered);
            outcome.short = match request {
                _ if outcome.met + outcome.incoming + outcome.ordered >= outcome.wanted => TradeShortfall::None,
                _ if import_from.is_empty() && buy_from.is_empty() && buy_at.is_empty() => TradeShortfall::NoTowns,
                _ if !rules.trades(town) => TradeShortfall::NoTradingHall,
                None => TradeShortfall::None,
                Some(q) if q.unpaid => TradeShortfall::CantPay,
                Some(q) if q.ordered == 0 => TradeShortfall::NoSource,
                Some(_) => TradeShortfall::None,
            };
        }
    }

    for town in &towns {
        let Ok(mut outcome) = outcomes.get_mut(town.settlement) else { continue };
        outcome.0 = results.iter().filter(|((t, _), _)| *t == town.settlement).map(|(&(_, r), list)| (r, list.clone())).collect();
    }
    orders.0 = ordered;
}
