use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

use super::{KingdomRefView, MoneyView, ResourceRefView, TownRefView};
use crate::components::*;
use crate::resources::{Calendar, GameDate, Give, Routes};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TradeLinkRefView {
    Town { town: String },
    Port { town: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum StockKeepView {
    Days { days: u32 },
    Amount { amount: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum LocalUseRefView {
    Households,
    Building { building: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StockBlockPlanView {
    pub keep: StockKeepView,
    pub imports: Vec<TradeLinkRefView>,
    pub exports: Vec<TradeLinkRefView>,
    #[serde(default)]
    pub uses: Vec<LocalUseRefView>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StockPlanView {
    pub blocks: Vec<StockBlockPlanView>,
    pub shared: Vec<TradeLinkRefView>,
    #[serde(default)]
    pub shared_uses: Vec<LocalUseRefView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalUseView {
    pub local: LocalUseRefView,
    pub name: String,
    pub count: u32,
    pub used: u32,
    pub need_a_day: u32,
    pub today: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TownChoiceView {
    pub id: String,
    pub name: String,
    pub kingdom: String,
    pub own: bool,
    pub port: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TheirStockView {
    pub block: Option<u32>,
    pub keep: Option<StockKeepView>,
    pub size: u32,
    pub fill: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeliveryView {
    pub road_days: Option<u32>,
    pub on_road: u32,
    pub arrives_in: Option<u32>,
    pub at_quay: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeLinkView {
    pub kind: &'static str,
    pub town: TownChoiceView,
    pub today: u32,
    pub moved: u32,
    pub money: Option<MoneyView>,
    pub short: &'static str,
    pub delivery: DeliveryView,
    pub theirs: Option<TheirStockView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FlowLineView {
    pub name: String,
    pub count: u32,
    pub amount: u32,
    pub harvest_in: Option<u32>,
    pub harvesting: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockBlockView {
    pub size: u32,
    pub fill: u32,
    pub wanted: u32,
    pub ordered: u32,
    pub imports: Vec<TradeLinkView>,
    pub exports: Vec<TradeLinkView>,
    pub uses: Vec<LocalUseView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockTabView {
    pub id: String,
    pub name: String,
    pub short: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TownStockView {
    pub id: String,
    pub name: String,
    pub kingdom: Option<KingdomRefView>,
    pub resource: ResourceRefView,
    pub resources: Vec<StockTabView>,
    pub days: u32,
    pub max_days: u32,
    pub capacity: u32,
    pub others: u32,
    pub held: u32,
    pub need_a_day: u32,
    pub made: u32,
    pub used: u32,
    pub spoiled: u32,
    pub imported: u32,
    pub exported: u32,
    pub sources: Vec<FlowLineView>,
    pub trades: bool,
    pub plan: StockPlanView,
    pub blocks: Vec<StockBlockView>,
    pub shared: u32,
    pub shared_exports: Vec<TradeLinkView>,
    pub shared_uses: Vec<LocalUseView>,
    pub offers: Vec<TownChoiceView>,
    pub asks: Vec<TownChoiceView>,
    pub towns: Vec<TownChoiceView>,
    pub ports: Vec<TownChoiceView>,
}

pub fn shortfall_name(short: TradeShortfall) -> &'static str {
    match short {
        TradeShortfall::None => "none",
        TradeShortfall::NoTradingHall => "noTradingHall",
        TradeShortfall::Waiting => "waiting",
        TradeShortfall::NoPact => "noPact",
        TradeShortfall::NoRoute => "noRoute",
        TradeShortfall::NoSurplus => "noSurplus",
        TradeShortfall::NotShort => "notShort",
        TradeShortfall::CantPay => "cantPay",
        TradeShortfall::NoPort => "noPort",
        TradeShortfall::PortFull => "portFull",
    }
}

impl StockPlanView {
    pub fn of(world: &World, plan: &StockPlan) -> Option<Self> {
        let links = |list: &[TradeLink]| list.iter().map(|&l| link_ref(world, l)).collect::<Option<Vec<_>>>();
        let uses = |list: &[LocalUse]| list.iter().map(|&u| use_ref(world, u)).collect::<Option<Vec<_>>>();
        Some(StockPlanView {
            blocks: plan
                .blocks
                .iter()
                .map(|b| {
                    Some(StockBlockPlanView {
                        keep: match b.keep {
                            StockKeep::Days(days) => StockKeepView::Days { days },
                            StockKeep::Amount(amount) => StockKeepView::Amount { amount },
                        },
                        imports: links(&b.imports)?,
                        exports: links(&b.exports)?,
                        uses: uses(&b.uses)?,
                    })
                })
                .collect::<Option<Vec<_>>>()?,
            shared: links(&plan.shared)?,
            shared_uses: uses(&plan.shared_uses)?,
        })
    }
}

fn link_ref(world: &World, link: TradeLink) -> Option<TradeLinkRefView> {
    let town = world.get::<SettlementId>(link.town())?.0.clone();
    Some(match link {
        TradeLink::Town(_) => TradeLinkRefView::Town { town },
        TradeLink::Port(_) => TradeLinkRefView::Port { town },
    })
}

fn use_ref(world: &World, local: LocalUse) -> Option<LocalUseRefView> {
    Some(match local {
        LocalUse::Households => LocalUseRefView::Households,
        LocalUse::Building(kind) => LocalUseRefView::Building { building: world.get::<BuildingKindId>(kind)?.0.clone() },
    })
}

fn local_uses(world: &World, settlement: Entity, resource: Entity, plan: &StockPlan, days: usize) -> Vec<(StockPlace, LocalUseView)> {
    let mut found: Vec<(LocalUse, LocalUseView)> = Vec::new();
    let households_need = keeper(world, settlement).and_then(|k| world.get::<BuildingNeeds>(k)).and_then(|n| n.households.get(&resource).copied()).unwrap_or(0);
    let mut sold = 0;
    let mut sold_today = 0;
    for b in town_buildings(world, settlement) {
        let Some(kind) = world.get::<BuildingOfKind>(b).map(|k| k.0) else { continue };
        let history = world.get::<BuildingHistory>(b);
        let amount = |days: usize, of: fn(&BuildingDay) -> &std::collections::BTreeMap<Entity, u32>| {
            history.map_or(0, |h| h.last(days).map(|d| of(d).get(&resource).copied().unwrap_or(0)).sum::<u32>())
        };
        if world.get::<BuildingPortHold>(b).is_none() {
            sold += amount(days, |d| &d.sold);
            sold_today += amount(1, |d| &d.sold);
        }
        let consumes = world.get::<BuildingKindConsumes>(kind);
        let listed = plan.blocks.iter().any(|bl| bl.uses.contains(&LocalUse::Building(kind))) || plan.shared_uses.contains(&LocalUse::Building(kind));
        let needs: u32 = daily_needs(consumes, 1).iter().filter(|(r, _)| *r == resource).map(|(_, n)| n).sum();
        if needs == 0 && !listed {
            continue;
        }
        let count = world.get::<BuildingCount>(b).map_or(1, |c| c.0);
        let working = world.get::<BuildingEnabled>(b).is_some_and(|e| e.0) && world.get::<BuildingStaff>(b).is_some_and(|s| s.share() > 0.0);
        let local = LocalUse::Building(kind);
        let Some(building) = world.get::<BuildingKindId>(kind).map(|id| id.0.clone()) else { continue };
        let i = match found.iter().position(|(u, _)| *u == local) {
            Some(i) => i,
            None => {
                found.push((local, LocalUseView { local: LocalUseRefView::Building { building }, name: kind_name(world, kind), count: 0, used: 0, need_a_day: 0, today: 0 }));
                found.len() - 1
            }
        };
        let view = &mut found[i].1;
        view.count += count;
        view.used += amount(days, |d| &d.consumed);
        view.today += amount(1, |d| &d.consumed);
        if working {
            view.need_a_day += needs * count;
        }
    }
    let households_listed = plan.blocks.iter().any(|bl| bl.uses.contains(&LocalUse::Households)) || plan.shared_uses.contains(&LocalUse::Households);
    if households_need > 0 || sold > 0 || households_listed {
        let count = world.get::<SettlementHouseholds>(settlement).map_or(0, |h| h.iter().count() as u32);
        found.insert(
            0,
            (LocalUse::Households, LocalUseView { local: LocalUseRefView::Households, name: "Households".into(), count, used: sold, need_a_day: households_need, today: sold_today }),
        );
    }
    found.into_iter().map(|(u, v)| (plan.use_place(u), v)).collect()
}

fn find<T: Component>(world: &mut World, id: &str, of: impl Fn(&T) -> &str) -> Option<Entity> {
    let mut query = world.query::<(Entity, &T)>();
    query.iter(world).find(|(_, t)| of(t) == id).map(|(e, _)| e)
}

fn town_buildings(world: &World, settlement: Entity) -> impl Iterator<Item = Entity> + '_ {
    world.get::<SettlementBuildings>(settlement).into_iter().flat_map(|bs| bs.iter())
}

fn keeper(world: &World, settlement: Entity) -> Option<Entity> {
    town_buildings(world, settlement).find(|&b| world.get::<BuildingKeeper>(b).is_some())
}

fn stores(world: &World, settlement: Entity) -> Vec<(Entity, u32)> {
    town_buildings(world, settlement)
        .filter_map(|b| {
            let kind = world.get::<BuildingOfKind>(b)?.0;
            let capacity = world.get::<BuildingKindCapacity>(kind)?.0;
            let count = world.get::<BuildingCount>(b).map_or(1, |c| c.0);
            Some((b, capacity * count))
        })
        .collect()
}

fn town_need(world: &World, settlement: Entity, resource: Entity) -> u32 {
    keeper(world, settlement).and_then(|k| world.get::<BuildingNeeds>(k)).and_then(|n| n.total().get(&resource).copied()).unwrap_or(0)
}

fn town_trades(world: &World, settlement: Entity) -> bool {
    town_buildings(world, settlement).any(|b| {
        let hall = world.get::<BuildingOfKind>(b).is_some_and(|k| world.get::<BuildingKindTradingHall>(k.0).is_some());
        hall && world.get::<BuildingEnabled>(b).is_some_and(|e| e.0) && world.get::<BuildingStaff>(b).is_some_and(|s| s.share() > 0.0)
    })
}

fn has_port(world: &World, settlement: Entity) -> bool {
    town_buildings(world, settlement).any(|b| world.get::<BuildingPortHold>(b).is_some())
}

fn made_and_used(world: &World, settlement: Entity, resource: Entity, days: usize) -> (u32, u32) {
    let (mut made, mut used) = (0, 0);
    for b in town_buildings(world, settlement) {
        let Some(history) = world.get::<BuildingHistory>(b) else { continue };
        let port = world.get::<BuildingPortHold>(b).is_some();
        for day in history.last(days) {
            made += day.produced.get(&resource).copied().unwrap_or(0);
            used += day.consumed.get(&resource).copied().unwrap_or(0);
            if !port {
                used += day.sold.get(&resource).copied().unwrap_or(0);
            }
        }
    }
    (made, used)
}

fn kind_name(world: &World, kind: Entity) -> String {
    world.get::<BuildingKindName>(kind).map_or(String::new(), |n| n.0.clone())
}

fn add_line(lines: &mut Vec<FlowLineView>, name: String, count: u32, amount: u32) -> usize {
    match lines.iter().position(|l| l.name == name) {
        Some(i) => {
            lines[i].count += count;
            lines[i].amount += amount;
            i
        }
        None => {
            lines.push(FlowLineView { name, count, amount, harvest_in: None, harvesting: false });
            lines.len() - 1
        }
    }
}

fn flow_lines(world: &World, settlement: Entity, resource: Entity, days: usize) -> (Vec<FlowLineView>, u32) {
    let calendar = world.resource::<Calendar>();
    let today = world.resource::<GameDate>().year_day();
    let mut sources = Vec::new();
    let mut spoiled = 0;
    for b in town_buildings(world, settlement) {
        let Some(kind) = world.get::<BuildingOfKind>(b).map(|k| k.0) else { continue };
        let count = world.get::<BuildingCount>(b).map_or(1, |c| c.0);
        let history: Vec<&BuildingDay> = world.get::<BuildingHistory>(b).map(|h| h.last(days).collect()).unwrap_or_default();
        let sum = |of: fn(&BuildingDay) -> &std::collections::BTreeMap<Entity, u32>| history.iter().map(|d| of(d).get(&resource).copied().unwrap_or(0)).sum::<u32>();
        let made = sum(|d| &d.produced);
        let makes = world.get::<BuildingKindProduces>(kind).is_some_and(|p| p.0.iter().any(|a| a.resource == resource));
        if makes || made > 0 {
            let i = add_line(&mut sources, kind_name(world, kind), count, made);
            if let Some(season) = world.get::<BuildingKindSeason>(kind) {
                let days = calendar.days_until(today, season.harvest);
                let line = &mut sources[i];
                line.harvest_in = Some(line.harvest_in.map_or(days, |d| d.min(days)));
                line.harvesting |= matches!(world.get::<BuildingCrop>(b), Some(BuildingCrop::Harvesting { .. }));
            }
        }
        spoiled += sum(|d| &d.rotted);
    }
    sources.sort_by(|a, b| b.amount.cmp(&a.amount).then(a.name.cmp(&b.name)));
    (sources, spoiled)
}

fn traded(world: &World, town: Entity, resource: Entity, days: usize) -> (u32, u32) {
    let mut moved = (0, 0);
    for day in world.get::<SettlementTrades>(town).into_iter().flat_map(|t| t.last(days)) {
        for (&(_, flow), amount) in day.iter().filter(|((r, _), _)| *r == resource) {
            match flow {
                TradeFlow::Received { .. } => moved.0 += amount.goods,
                TradeFlow::Sent { .. } => moved.1 += amount.goods,
            }
        }
    }
    moved
}

fn port_buildings(world: &World, town: Entity) -> impl Iterator<Item = Entity> + '_ {
    town_buildings(world, town).filter(|&b| world.get::<BuildingPortHold>(b).is_some())
}

fn delivery(world: &World, town: Entity, resource: Entity, link: TradeLink, import: bool) -> DeliveryView {
    let other = link.town();
    let (from, to) = if import { (other, town) } else { (town, other) };
    let carried = |give: Give| match (link, import) {
        (TradeLink::Town(_), _) => matches!(give, Give::Supply | Give::Sell),
        (TradeLink::Port(_), true) => matches!(give, Give::Landed(_)),
        (TradeLink::Port(_), false) => matches!(give, Give::Export(_)),
    };
    let mut on_road = 0;
    let mut arrives_in: Option<u32> = None;
    for e in world.iter_entities() {
        let (Some(cargo), Some(trip), Some(home)) = (e.get::<WagonCargo>(), e.get::<WagonTrip>(), e.get::<WagonHome>()) else { continue };
        let heading = match *trip {
            WagonTrip::Out { to, day, days, .. } => Some((to, days.saturating_sub(day))),
            WagonTrip::Back { day, days, .. } => Some((home.0, days.saturating_sub(day))),
            WagonTrip::Home => None,
        };
        for load in &cargo.0 {
            let o = load.order;
            if o.from != from || o.to != to || o.resource != resource || !carried(o.give) {
                continue;
            }
            on_road += load.amount;
            if let Some((_, left)) = heading.filter(|&(dest, _)| dest == to) {
                arrives_in = Some(arrives_in.map_or(left, |a| a.min(left)));
            }
        }
    }
    let at_quay = match (link, import) {
        (TradeLink::Port(p), true) => port_buildings(world, p).filter_map(|b| world.get::<BuildingPortLanded>(b)).map(|l| l.get(town, resource)).sum(),
        (TradeLink::Port(p), false) => port_buildings(world, p)
            .filter_map(|b| world.get::<BuildingPortHold>(b))
            .map(|h| h.0.get(&(town, resource)).copied().unwrap_or(0))
            .sum(),
        _ => 0,
    };
    let road_days = if other == town { Some(0) } else { world.get_resource::<Routes>().and_then(|r| r.days(town, other)) };
    DeliveryView { road_days, on_road, arrives_in, at_quay }
}

fn their_stock(world: &World, town: Entity, resource: Entity, link: TradeLink, import: bool) -> Option<TheirStockView> {
    let TradeLink::Town(other) = link else { return None };
    let plan = world.get::<SettlementStock>(other)?.0.get(&resource)?;
    let outcome = world.get::<SettlementStockOutcomes>(other).and_then(|o| o.0.get(&resource)).cloned().unwrap_or_default();
    let place = if import {
        plan.exports_from(town)?
    } else {
        StockPlace::Block(plan.blocks.iter().position(|b| b.imports.contains(&TradeLink::Town(town)))?)
    };
    Some(match place {
        StockPlace::Block(i) => {
            let o = outcome.blocks.get(i).cloned().unwrap_or_default();
            TheirStockView {
                block: Some(i as u32),
                keep: plan.blocks.get(i).map(|b| match b.keep {
                    StockKeep::Days(days) => StockKeepView::Days { days },
                    StockKeep::Amount(amount) => StockKeepView::Amount { amount },
                }),
                size: o.size,
                fill: o.fill,
            }
        }
        StockPlace::Shared => TheirStockView { block: None, keep: None, size: outcome.shared, fill: outcome.shared },
    })
}

fn town_short(world: &World, town: Entity, resource: Entity) -> bool {
    world.get::<SettlementStockOutcomes>(town).and_then(|o| o.0.get(&resource)).is_some_and(|o| {
        let problem = |l: &LinkOutcome| !matches!(l.short, TradeShortfall::None | TradeShortfall::NotShort | TradeShortfall::NoSurplus);
        o.blocks.iter().any(|b| b.fill + b.ordered < b.size && b.imports.iter().all(problem))
    })
}

fn choice(world: &World, town: Entity, of: Entity) -> Option<TownChoiceView> {
    let tref = TownRefView::of(world, of)?;
    let kingdom_of = |t: Entity| world.get::<SettlementKingdom>(t).map(|k| k.0);
    Some(TownChoiceView {
        id: tref.id,
        name: tref.name,
        kingdom: kingdom_of(of).and_then(|k| world.get::<KingdomName>(k)).map_or(String::new(), |n| n.0.clone()),
        own: kingdom_of(of).is_some() && kingdom_of(of) == kingdom_of(town),
        port: has_port(world, of),
    })
}

fn all_settlements(world: &World) -> Vec<Entity> {
    world.iter_entities().filter(|e| e.contains::<SettlementId>()).map(|e| e.id()).collect()
}

fn sorted_resources(world: &mut World) -> Vec<Entity> {
    let mut all = world.query::<(Entity, &ResourceOrder)>();
    let mut list: Vec<(Entity, ResourceOrder)> = all.iter(world).map(|(e, o)| (e, *o)).collect();
    list.sort_by_key(|&(_, o)| o);
    list.into_iter().map(|(e, _)| e).collect()
}

fn link_moved(world: &World, town: Entity, resource: Entity, link: TradeLink, import: bool, range: usize) -> (u32, u64) {
    let mut moved = (0, 0);
    for day in world.get::<SettlementTrades>(town).into_iter().flat_map(|t| t.last(range)) {
        for (&(_, flow), amount) in day.iter().filter(|((r, _), _)| *r == resource) {
            let matches = match (flow, link, import) {
                (TradeFlow::Received { from, give: Give::Supply | Give::Sell }, TradeLink::Town(t), true) => from == t,
                (TradeFlow::Received { from, give: Give::Overseas(_) | Give::Landed(_) }, TradeLink::Port(t), true) => from == t,
                (TradeFlow::Sent { to, give: Give::Supply | Give::Sell }, TradeLink::Town(t), false) => to == t,
                (TradeFlow::Sent { to, give: Give::Export(_) }, TradeLink::Port(t), false) => to == t,
                _ => false,
            };
            if matches {
                moved.0 += amount.goods;
                moved.1 += amount.money;
            }
        }
    }
    moved
}

impl TownStockView {
    pub fn of(world: &mut World, settlement_id: &str, resource_id: &str, days: u32) -> Option<Self> {
        let town = find::<SettlementId>(world, settlement_id, |s| &s.0)?;
        let resource_list = sorted_resources(world);
        let resource = find::<ResourceId>(world, resource_id, |r| &r.0).or_else(|| resource_list.first().copied())?;
        let world = &*world;
        let range = days as usize;
        let tref = TownRefView::of(world, town)?;
        let plan = world.get::<SettlementStock>(town).and_then(|s| s.0.get(&resource)).cloned().unwrap_or_default();
        let outcome = world.get::<SettlementStockOutcomes>(town).and_then(|o| o.0.get(&resource)).cloned().unwrap_or_default();
        let everyone = all_settlements(world);

        let link_view = |link: TradeLink, out: Option<&LinkOutcome>, import: bool| -> Option<TradeLinkView> {
            let (moved, money) = link_moved(world, town, resource, link, import, range);
            let out = out.copied().unwrap_or_default();
            Some(TradeLinkView {
                kind: if matches!(link, TradeLink::Town(_)) { "town" } else { "port" },
                town: choice(world, town, link.town())?,
                today: out.today,
                moved,
                money: (money > 0).then(|| MoneyView::of_sum(world, money as f64)).flatten(),
                short: shortfall_name(out.short),
                delivery: delivery(world, town, resource, link, import),
                theirs: their_stock(world, town, resource, link, import),
            })
        };
        let links = |list: &[TradeLink], outs: &[LinkOutcome], import: bool| -> Vec<TradeLinkView> {
            list.iter().enumerate().filter_map(|(i, &l)| link_view(l, outs.get(i), import)).collect()
        };
        let need = town_need(world, town, resource);
        let mut uses = local_uses(world, town, resource, &plan, range);
        let mut uses_at = |place: StockPlace| -> Vec<LocalUseView> {
            let (here, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut uses).into_iter().partition(|(p, _)| *p == place);
            uses = rest;
            here.into_iter().map(|(_, v)| v).collect()
        };
        let blocks = plan
            .blocks
            .iter()
            .enumerate()
            .map(|(i, block)| {
                let o = outcome.blocks.get(i).cloned().unwrap_or_default();
                StockBlockView {
                    size: o.size,
                    fill: o.fill,
                    wanted: o.wanted,
                    ordered: o.ordered,
                    imports: links(&block.imports, &o.imports, true),
                    exports: links(&block.exports, &o.exports, false),
                    uses: uses_at(StockPlace::Block(i)),
                }
            })
            .collect();

        let plan_of = |t: Entity| world.get::<SettlementStock>(t).and_then(|s| s.0.get(&resource));
        let mut offers = Vec::new();
        let mut asks = Vec::new();
        let mut towns = Vec::new();
        let mut ports = Vec::new();
        for &other in &everyone {
            let Some(c) = choice(world, town, other) else { continue };
            if other != town {
                let theirs = plan_of(other);
                if theirs.is_some_and(|p| p.exports_from(town).is_some()) && !plan.imports_from(other) {
                    offers.push(c.clone());
                }
                if theirs.is_some_and(|p| p.imports_from(town)) && plan.exports_from(other).is_none() {
                    asks.push(c.clone());
                }
                towns.push(c.clone());
            }
            if c.port {
                ports.push(c);
            }
        }
        let order = |a: &TownChoiceView, b: &TownChoiceView| (!a.own, &a.kingdom, &a.name).cmp(&(!b.own, &b.kingdom, &b.name));
        for list in [&mut offers, &mut asks, &mut towns, &mut ports] {
            list.sort_by(order);
        }

        let stores = stores(world, town);
        let capacity = stores.iter().map(|&(_, c)| c).sum();
        let mut held = 0;
        let mut others = 0;
        for &(b, _) in &stores {
            let Some(pile) = world.get::<BuildingStockpile>(b) else { continue };
            held += pile.get(resource);
            others += pile.total() - pile.get(resource);
        }
        let (made, used) = made_and_used(world, town, resource, range);
        let (sources, spoiled) = flow_lines(world, town, resource, range);
        let shared_uses = uses_at(StockPlace::Shared);
        let (imported, exported) = traded(world, town, resource, range);
        let covered = world.get::<SettlementTrades>(town).map_or(0, |t| t.last(range).count() as u32);

        Some(TownStockView {
            id: tref.id,
            name: tref.name,
            kingdom: world.get::<SettlementKingdom>(town).and_then(|k| KingdomRefView::of(world, k.0)),
            resource: ResourceRefView::of(world, resource)?,
            resources: resource_list
                .iter()
                .filter_map(|&r| {
                    let rref = ResourceRefView::of(world, r)?;
                    Some(StockTabView { id: rref.id, name: rref.name, short: town_short(world, town, r) })
                })
                .collect(),
            days: covered,
            max_days: world.resource::<crate::resources::Calendar>().year_days(),
            capacity,
            others,
            held,
            need_a_day: need,
            made,
            used,
            spoiled,
            imported,
            exported,
            sources,
            trades: town_trades(world, town),
            plan: StockPlanView::of(world, &plan)?,
            blocks,
            shared: outcome.shared.min(held),
            shared_exports: links(&plan.shared, &outcome.shared_exports, false),
            shared_uses,
            offers,
            asks,
            towns,
            ports,
        })
    }
}

impl TownStockView {
    pub fn all(world: &mut World, settlement_id: &str, days: u32) -> Vec<Self> {
        let ids: Vec<String> = sorted_resources(world).into_iter().filter_map(|r| world.get::<ResourceId>(r).map(|id| id.0.clone())).collect();
        ids.iter().filter_map(|id| TownStockView::of(world, settlement_id, id, days)).collect()
    }
}

pub(crate) fn first_kingdom(world: &mut World) -> Option<Entity> {
    let mut kingdoms = world.query::<(Entity, &KingdomName)>();
    kingdoms.iter(world).min_by(|a, b| a.1.0.cmp(&b.1.0)).map(|(k, _)| k)
}
