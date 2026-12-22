use std::collections::{BTreeMap, BTreeSet};

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::resources::{Coinage, Give, Order, Orders, Routes};
use crate::systems::{HarvestDays, KingdomStores, KingdomTreasuries, TownStock};

const MADE_DAYS: usize = 7;

#[derive(Debug, Clone, Copy)]
struct Deal {
    agreement: Entity,
    mode: AgreementMode,
    carries: u32,
}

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
    fn left(&self, place: StockPlace) -> u32 {
        match place {
            StockPlace::Block(i) => self.blocks[i],
            StockPlace::Shared => self.shared,
        }
    }

    fn at(&mut self, place: StockPlace) -> &mut u32 {
        match place {
            StockPlace::Block(i) => &mut self.blocks[i],
            StockPlace::Shared => &mut self.shared,
        }
    }
}

struct Request {
    to: Entity,
    resource: Entity,
    need: u32,
    held: u32,
    sizes: Vec<u32>,
}

pub fn allocating_goods(
    routes: Res<Routes>,
    coinage: Res<Coinage>,
    harvests: HarvestDays,
    stock: TownStock,
    settlements: Query<(Entity, &SettlementBuildings)>,
    needs: Query<&BuildingNeeds>,
    yards: Query<(&BuildingOfKind, &BuildingStaff, &BuildingEnabled)>,
    wagon_kinds: Query<&BuildingKindWagons>,
    mut agreements: Query<(Entity, &AgreementRoute, &AgreementResource, &AgreementMode, &AgreementCarts, &mut AgreementAim)>,
    ports: Query<(Entity, &BuildingSettlement, &BuildingOfKind, &BuildingLogistics, &BuildingPortHold)>,
    port_kinds: Query<&BuildingKindPort>,
    prices: Query<&ResourcePrice>,
    stores: KingdomStores,
    mut treasuries: KingdomTreasuries,
    mut outcomes: Query<&mut SettlementStockOutcomes>,
    mut orders: ResMut<Orders>,
) {
    let (until_harvest, _) = harvests.until();
    let towns: Vec<_> = settlements.iter().filter_map(|(s, _)| stores.town(s)).collect();
    let need = |town: &crate::systems::Town, r: Entity| needs.get(town.keeper).ok().and_then(|n| n.total().get(&r).copied()).unwrap_or(0);
    let price = |r: Entity| prices.get(r).map_or(0, |p| p.0);

    let mut yard_of: BTreeMap<Entity, (f32, u32)> = BTreeMap::new();
    for (town, list) in &settlements {
        for b in list.iter() {
            let Ok((kind, staff, on)) = yards.get(b) else { continue };
            if let Ok(w) = wagon_kinds.get(kind.0) {
                yard_of.entry(town).or_insert((if on.0 { staff.share() } else { 0.0 }, w.capacity));
            }
        }
    }
    let mut deals: BTreeMap<(AgreementKind, Entity, Entity, Entity), Deal> = BTreeMap::new();
    for (agreement, route, resource, mode, carts, _) in &agreements {
        let days = routes.days(route.from, route.to).unwrap_or(1);
        let mut staffed = 0.0;
        let mut capacity = 0;
        for town in [route.from, route.to] {
            let Some(&(share, c)) = yard_of.get(&town) else { continue };
            staffed += carts.of(route, town) as f32 * share;
            capacity = capacity.max(c);
        }
        let carries = agreement_throughput(staffed, capacity, days);
        deals.insert((route.kind, route.from, route.to, resource.0), Deal { agreement, mode: *mode, carries });
    }
    let deal = |kind: AgreementKind, from: Entity, to: Entity, r: Entity| deals.get(&(kind, from, to, r)).copied();
    let mut aims: BTreeMap<Entity, AgreementAim> = BTreeMap::new();

    let mut port_at: BTreeMap<Entity, Port> = BTreeMap::new();
    let mut port_room: BTreeMap<Entity, u32> = BTreeMap::new();
    for (port, at, of_kind, logistics, hold) in &ports {
        let here = Port { port, town: at.0, sells_at: port_kinds.get(of_kind.0).map_or(1.0, |k| k.sells_at) };
        port_at.entry(at.0).and_modify(|p| if port < p.port { *p = here }).or_insert(here);
        port_room.insert(port, hold.room(logistics.capacity));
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
                _ if deal(AgreementKind::Town, from, to, r).is_none() => TradeShortfall::NoCarts,
                _ => TradeShortfall::None,
            },
            TradeLink::Port(at) => match port_at.get(&at) {
                None => TradeShortfall::NoPort,
                Some(p) if !reaches(to, p.town) => TradeShortfall::NoRoute,
                Some(p) if p.town != to && deal(AgreementKind::PortPurchase, p.town, to, r).is_none() => TradeShortfall::NoCarts,
                Some(_) => TradeShortfall::None,
            },
        }
    };

    let mut results: BTreeMap<(Entity, Entity), StockOutcome> = BTreeMap::new();
    let mut spare: BTreeMap<(Entity, Entity), Spare> = BTreeMap::new();
    let mut surplus: BTreeMap<(Entity, Entity), u32> = BTreeMap::new();
    let mut requests: Vec<Request> = Vec::new();
    for town in &towns {
        for r in stock.resources(town.settlement) {
            let Some(plan) = stock.plan(town.settlement, r) else { continue };
            let n = need(town, r);
            let made = stock.made(town.settlement, r, MADE_DAYS);
            let key = (town.settlement, r);
            let sizes = plan.sizes(n, until_harvest.get(&r).copied().unwrap_or(0));
            let held = stores.held(town, r);
            let (fills, shared) = StockPlan::fills(&sizes, held);
            let mut outcome = StockOutcome { blocks: Vec::new(), shared, shared_exports: Vec::new() };
            for (i, block) in plan.blocks.iter().enumerate() {
                let imports = block.imports.iter().map(|&l| LinkOutcome { today: 0, short: import_status(town.settlement, l, r) }).collect();
                outcome.blocks.push(BlockOutcome { size: sizes[i], fill: fills[i], wanted: sizes[i] - fills[i], ordered: 0, imports, exports: Vec::new() });
            }
            if stock.trades(town.settlement) && plan.blocks.iter().any(|b| !b.imports.is_empty()) {
                requests.push(Request { to: town.settlement, resource: r, need: n.saturating_sub(made), held, sizes: sizes.clone() });
            }
            surplus.insert(key, made.saturating_sub(n));
            spare.insert(key, Spare { blocks: fills, shared });
            results.insert(key, outcome);
        }
    }

    let outranks = |a: &Request, b: &Request| {
        a.resource == b.resource
            && a.to != b.to
            && towns.iter().any(|g| {
                let r = a.resource;
                let takes = |to| stock.plan(to, r).is_some_and(|p| p.imports_from(g.settlement));
                takes(a.to) && takes(b.to) && stock.plan(g.settlement, r).is_some_and(|p| p.serves_before(a.to, b.to))
            })
    };
    let mut queue = Vec::with_capacity(requests.len());
    while !requests.is_empty() {
        let next = (0..requests.len()).find(|&i| !requests.iter().any(|o| outranks(o, &requests[i]))).unwrap_or(0);
        queue.push(requests.remove(next));
    }

    let mut spare_fully = spare.clone();
    let mut port_room_fully = port_room.clone();

    let mut budgets: BTreeMap<Entity, u64> = BTreeMap::new();
    let mut budget = |treasuries: &mut KingdomTreasuries, town: Entity| -> Option<(Entity, u64)> {
        let kingdom = stock.kingdom(town)?;
        let left = *budgets.entry(kingdom).or_insert_with(|| treasuries.of(town).map_or(0, |t| coinage.worth(&t.0)));
        Some((kingdom, left))
    };
    let mut spent: BTreeMap<Entity, u64> = BTreeMap::new();

    let mut ordered: BTreeMap<Order, u32> = BTreeMap::new();
    let mut gave: BTreeMap<(Entity, Entity, Entity), (u32, TradeShortfall)> = BTreeMap::new();
    let mut asked: BTreeSet<(Entity, Entity, Entity)> = BTreeSet::new();
    for Request { to, resource: r, need, held, sizes } in queue {
        let Some(plan) = stock.plan(to, r) else { continue };
        let mut covered = 0;
        let mut covered_fully = 0;
        let mut target = 0;
        for (i, block) in plan.blocks.iter().enumerate() {
            target += sizes[i];
            let mut links = Vec::new();
            let mut block_ordered = 0;
            for &link in &block.imports {
                let mut out = LinkOutcome { today: 0, short: import_status(to, link, r) };
                if out.short != TradeShortfall::None {
                    links.push(out);
                    continue;
                }
                let found = match link {
                    TradeLink::Town(from) => deal(AgreementKind::Town, from, to, r),
                    TradeLink::Port(at) => port_at.get(&at).filter(|p| p.town != to).and_then(|p| deal(AgreementKind::PortPurchase, p.town, to, r)),
                };
                let mode = found.map_or_else(AgreementMode::default, |d| d.mode);
                let gap = (target as u64 * mode.hold() as u64 / 100) as i64 - held as i64;
                let desire = mode.aim(need, gap);
                let wanted = match mode {
                    AgreementMode::Fixed(_) => desire,
                    AgreementMode::Auto { .. } => desire.saturating_sub(covered),
                };
                let carries = found.map_or(u32::MAX, |d| d.carries);
                let (short, limit, drawn) = match link {
                    TradeLink::Town(from) => {
                        let Some(place) = stock.plan(from, r).and_then(|p| p.exports_from(to)) else {
                            links.push(out);
                            continue;
                        };
                        asked.insert((from, to, r));
                        let avail = spare.get_mut(&(from, r)).map_or(0, |s| *s.at(place));
                        let foreign = stock.kingdom(from) != stock.kingdom(to);
                        let affordable = match budget(&mut treasuries, to) {
                            _ if !foreign || price(r) == 0 => u32::MAX,
                            Some((kingdom, money)) => (money.saturating_sub(spent.get(&kingdom).copied().unwrap_or(0)) / price(r)).min(u32::MAX as u64) as u32,
                            None => 0,
                        };
                        let limit = spare_fully.get(&(from, r)).map_or(0, |s| s.left(place)).min(affordable);
                        let movable = wanted.min(avail).min(affordable);
                        let unpaid = affordable < wanted.min(avail);
                        let amount = movable.min(carries);
                        if amount > 0 {
                            if foreign
                                && price(r) > 0
                                && let Some(kingdom) = stock.kingdom(to)
                            {
                                *spent.entry(kingdom).or_default() += amount as u64 * price(r);
                            }
                            if let Some(s) = spare.get_mut(&(from, r)) {
                                *s.at(place) -= amount;
                            }
                            let give = if foreign { Give::Sell } else { Give::Supply };
                            *ordered.entry(Order { from, to, resource: r, give }).or_default() += amount;
                        }
                        let short = match () {
                            _ if amount > 0 => TradeShortfall::None,
                            _ if wanted == 0 => TradeShortfall::NotShort,
                            _ if unpaid => TradeShortfall::CantPay,
                            _ if movable > 0 => TradeShortfall::NoCarts,
                            _ => TradeShortfall::NoSurplus,
                        };
                        let g = gave.entry((from, to, r)).or_default();
                        g.0 += amount;
                        g.1 = short;
                        out.today = amount;
                        (short, limit, Some((from, place)))
                    }
                    TradeLink::Port(at) => {
                        let (Some(port), Some((kingdom, money))) = (port_at.get(&at).copied(), budget(&mut treasuries, to)) else {
                            links.push(out);
                            continue;
                        };
                        let money = money.saturating_sub(spent.get(&kingdom).copied().unwrap_or(0));
                        let cost = (price(r) as f64 * port.sells_at as f64).ceil() as u64;
                        let affordable = if cost == 0 { u32::MAX } else { (money / cost).min(u32::MAX as u64) as u32 };
                        let movable = wanted.min(affordable);
                        let amount = movable.min(carries);
                        if amount > 0 {
                            *spent.entry(kingdom).or_default() += amount as u64 * cost;
                            *ordered.entry(Order { from: port.town, to, resource: r, give: Give::Overseas(port.port) }).or_default() += amount;
                        }
                        out.today = amount;
                        let short = match () {
                            _ if amount > 0 => TradeShortfall::None,
                            _ if wanted == 0 => TradeShortfall::NotShort,
                            _ if movable > 0 => TradeShortfall::NoCarts,
                            _ => TradeShortfall::CantPay,
                        };
                        (short, affordable, None)
                    }
                };
                out.short = short;
                covered += out.today;
                block_ordered += out.today;
                let fully = match mode {
                    AgreementMode::Fixed(_) => desire,
                    AgreementMode::Auto { .. } => desire.saturating_sub(covered_fully),
                }
                .min(limit);
                covered_fully += fully;
                if let Some((from, place)) = drawn
                    && let Some(s) = spare_fully.get_mut(&(from, r))
                {
                    *s.at(place) -= fully;
                }
                if let Some(d) = found {
                    let state = if wanted == 0 && desire > 0 { AgreementState::Covered } else { AgreementState::of(need, gap, desire) };
                    aims.insert(d.agreement, AgreementAim { wanted, movable: fully, need, state });
                }
                links.push(out);
            }
            if let Some(b) = results.get_mut(&(to, r)).and_then(|o| o.blocks.get_mut(i)) {
                b.ordered = block_ordered;
                b.imports = links;
            }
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
                            let (given, why) = gave.get(&(from, to, r)).copied().unwrap_or_default();
                            let short = match () {
                                _ if !trades => TradeShortfall::NoTradingHall,
                                _ if given > 0 => TradeShortfall::None,
                                _ if !stock.plan(to, r).is_some_and(|p| p.imports_from(from)) => TradeShortfall::Waiting,
                                _ if !stock.trades(to) => TradeShortfall::NoTradingHall,
                                _ if !stock.partners(from, to) => TradeShortfall::NoPact,
                                _ if routes.days(from, to).is_none() => TradeShortfall::NoRoute,
                                _ if deal(AgreementKind::Town, from, to, r).is_none() => TradeShortfall::NoCarts,
                                _ if !asked.contains(&(from, to, r)) => TradeShortfall::NotShort,
                                _ => why,
                            };
                            LinkOutcome { today: given, short }
                        }
                        TradeLink::Port(at) => match port_at.get(&at).copied() {
                            None => LinkOutcome { today: 0, short: TradeShortfall::NoPort },
                            Some(p) if !reaches(from, p.town) => LinkOutcome { today: 0, short: TradeShortfall::NoRoute },
                            Some(_) if !trades => LinkOutcome { today: 0, short: TradeShortfall::NoTradingHall },
                            Some(p) if p.town != from && deal(AgreementKind::PortSale, from, p.town, r).is_none() => {
                                LinkOutcome { today: 0, short: TradeShortfall::NoCarts }
                            }
                            Some(port) => {
                                let free = port_room.get(&port.port).copied().unwrap_or(0);
                                let avail = spare.get_mut(&(from, r)).map_or(0, |s| *s.at(place));
                                let found = (port.town != from).then(|| deal(AgreementKind::PortSale, from, port.town, r)).flatten();
                                let extra = surplus.get(&(from, r)).copied().unwrap_or(0);
                                let wanted = match found.map(|d| d.mode) {
                                    None => avail,
                                    Some(AgreementMode::Fixed(daily)) => daily,
                                    Some(AgreementMode::Auto { .. }) => extra + avail.div_ceil(REFILL_DAYS),
                                };
                                let movable = wanted.min(avail).min(free);
                                let free_fully = port_room_fully.get(&port.port).copied().unwrap_or(0);
                                let avail_fully = spare_fully.get(&(from, r)).map_or(0, |s| s.left(place));
                                let sells_fully = match found.map(|d| d.mode) {
                                    None => avail_fully,
                                    Some(AgreementMode::Fixed(daily)) => daily,
                                    Some(AgreementMode::Auto { .. }) => extra + avail_fully.div_ceil(REFILL_DAYS),
                                }
                                .min(avail_fully)
                                .min(free_fully);
                                *port_room_fully.entry(port.port).or_default() -= sells_fully;
                                if let Some(s) = spare_fully.get_mut(&(from, r)) {
                                    *s.at(place) -= sells_fully;
                                }
                                let amount = movable.min(found.map_or(u32::MAX, |d| d.carries));
                                if amount > 0 {
                                    *ordered.entry(Order { from, to: port.town, resource: r, give: Give::Export(port.port) }).or_default() += amount;
                                    *port_room.entry(port.port).or_default() -= amount;
                                    if let Some(s) = spare.get_mut(&(from, r)) {
                                        *s.at(place) -= amount;
                                    }
                                }
                                if let Some(d) = found {
                                    let state = if movable > 0 { AgreementState::Selling } else { AgreementState::Idle };
                                    aims.insert(d.agreement, AgreementAim { wanted: movable, movable: sells_fully, need: extra, state });
                                }
                                let short = match () {
                                    _ if amount > 0 => TradeShortfall::None,
                                    _ if avail == 0 => TradeShortfall::NoSurplus,
                                    _ if free == 0 => TradeShortfall::PortFull,
                                    _ => TradeShortfall::NoCarts,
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

    for (agreement, .., mut aim) in &mut agreements {
        let fresh = aims.get(&agreement).copied().unwrap_or_default();
        if *aim != fresh {
            *aim = fresh;
        }
    }
    for town in &towns {
        let Ok(mut outcome) = outcomes.get_mut(town.settlement) else { continue };
        outcome.0 = results.iter().filter(|((t, _), _)| *t == town.settlement).map(|(&(_, r), o)| (r, o.clone())).collect();
    }
    orders.0 = ordered;
}
