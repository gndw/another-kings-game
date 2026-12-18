use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::resources::{Coinage, Give, Order, Orders, Routes};
use crate::systems::{HarvestDays, KingdomStores, KingdomTreasuries, TownRules};

const ORDER_DAYS: u32 = 5;

#[derive(Debug, Clone, Copy)]
struct Request {
    wanted: u32,
    ordered: u32,
    unpaid: bool,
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
    let mut all_ports = Vec::new();
    let mut port_room: BTreeMap<Entity, u32> = BTreeMap::new();
    for (port, at, of_kind, logistics, hold, landed) in &ports {
        all_ports.push(Port { port, town: at.0, sells_at: port_kinds.get(of_kind.0).map_or(1.0, |k| k.sells_at) });
        port_room.insert(port, hold.room(logistics.capacity).saturating_sub(to_port.get(&port).copied().unwrap_or(0)));
        for (&(buyer, r), &n) in &landed.0 {
            *incoming.entry((buyer, r)).or_default() += n;
        }
    }
    let nearest_port = |town: Entity| {
        all_ports
            .iter()
            .filter_map(|p| if p.town == town { Some((0, *p)) } else { routes.days(town, p.town).map(|d| (d, *p)) })
            .min_by_key(|&(days, p)| (days, p.port))
            .map(|(_, p)| p)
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
            let wanted = rules
                .of(town.settlement, r)
                .iter()
                .filter_map(|rule| match *rule {
                    StockRule::Reserve { days, import: true } => Some(target(n, days, r).saturating_sub(avail)),
                    _ => None,
                })
                .max()
                .unwrap_or(0);
            if wanted > 0 && wanted >= n * ORDER_DAYS {
                requests.insert(key, Request { wanted, ordered: 0, unpaid: false });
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
    let mut results: BTreeMap<(Entity, Entity), Vec<RuleOutcome>> = BTreeMap::new();
    for town in &towns {
        let trades = rules.trades(town.settlement);
        for r in rules.resources(town.settlement) {
            let n = need(town, r);
            let key = (town.settlement, r);
            let mut left = stores.held(town, r).saturating_sub(promised.get(&key).copied().unwrap_or(0));
            let mut claimed = 0;
            let mut list = Vec::new();
            for rule in rules.of(town.settlement, r) {
                if let StockRule::Reserve { days, .. } = *rule {
                    let wanted = target(n, days, r);
                    let claim = left.min(wanted.saturating_sub(claimed));
                    left -= claim;
                    claimed += claim;
                    list.push(RuleOutcome { wanted, met: claimed.min(wanted), ..Default::default() });
                    continue;
                }

                if let StockRule::Export = rule {
                    let Some(port) = nearest_port(town.settlement) else {
                        list.push(RuleOutcome { short: TradeShortfall::NoPort, ..Default::default() });
                        continue;
                    };
                    let room = port_room.get(&port.port).copied().unwrap_or(0);
                    let sent = if trades { left.min(room) } else { 0 };
                    if sent > 0 {
                        *ordered.entry(Order { from: town.settlement, to: port.town, resource: r, give: Give::Export(port.port) }).or_default() += sent;
                        *port_room.entry(port.port).or_default() -= sent;
                        left -= sent;
                    }
                    let short = match () {
                        _ if !trades => TradeShortfall::NoTradingHall,
                        _ if sent > 0 => TradeShortfall::None,
                        _ if room == 0 => TradeShortfall::PortFull,
                        _ => TradeShortfall::NoSurplus,
                    };
                    list.push(RuleOutcome { wanted: room, met: sent, short, ..Default::default() });
                    continue;
                }

                let (give, mut takers): (Give, Vec<Entity>) = match *rule {
                    StockRule::SupplyTown(to) => (Give::Town(to), vec![to]),
                    StockRule::SupplyKingdom => {
                        let ours = |to: Entity| rules.kingdom(to).is_some() && rules.kingdom(to) == rules.kingdom(town.settlement);
                        (Give::Kingdom, requests.keys().filter(|&&(to, g)| g == r && ours(to)).map(|&(to, _)| to).collect())
                    }
                    StockRule::SellToPartners => {
                        let theirs = |to: Entity| rules.kingdom(to) != rules.kingdom(town.settlement) && rules.partners(town.settlement, to);
                        (Give::Partners, requests.keys().filter(|&&(to, g)| g == r && theirs(to)).map(|&(to, _)| to).collect())
                    }
                    _ => continue,
                };
                takers.retain(|&to| to != town.settlement && rules.partners(town.settlement, to) && routes.days(town.settlement, to).is_some());
                takers.sort_by_key(|&to| (routes.days(town.settlement, to), to));
                let (mut wanted, mut given, mut unpaid) = (0, 0, false);
                for to in takers {
                    let Some(request) = requests.get_mut(&(to, r)) else { continue };
                    wanted += request.left();
                    let mut amount = if trades { left.min(request.left()) } else { 0 };

                    let foreign = rules.kingdom(to) != rules.kingdom(town.settlement);
                    if foreign && amount > 0 && price(r) > 0 {
                        let Some((kingdom, money)) = budget(&mut treasuries, to) else { continue };
                        let money = money.saturating_sub(spent.get(&kingdom).copied().unwrap_or(0));
                        let affordable = (money / price(r)).min(u32::MAX as u64) as u32;
                        if affordable < amount {
                            request.unpaid = true;
                            unpaid = true;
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
                    given += amount;
                }
                let short = match () {
                    _ if !trades => TradeShortfall::NoTradingHall,
                    _ if given > 0 => TradeShortfall::None,
                    _ if wanted == 0 => TradeShortfall::NobodyShort,
                    _ if unpaid => TradeShortfall::CantPay,
                    _ => TradeShortfall::NoSurplus,
                };
                list.push(RuleOutcome { wanted, met: given, short, ..Default::default() });
            }
            results.insert(key, list);
        }
    }

    for (&(to, r), request) in requests.iter_mut() {
        let Some(port) = nearest_port(to).filter(|_| request.left() > 0) else { continue };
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
        let request = requests.get(&(town, r)).copied();
        let incoming = incoming.get(&(town, r)).copied().unwrap_or(0);
        for (outcome, rule) in list.iter_mut().zip(rules.of(town, r)) {
            let StockRule::Reserve { import, .. } = *rule else { continue };
            outcome.incoming = incoming;
            outcome.ordered = request.map_or(0, |q| q.ordered);
            outcome.short = match request {
                _ if outcome.met + outcome.incoming + outcome.ordered >= outcome.wanted => TradeShortfall::None,
                _ if !import => TradeShortfall::ImportOff,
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
