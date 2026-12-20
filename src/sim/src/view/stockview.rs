use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

use super::{KingdomRefView, MoneyView, ResourceRefView, TownRefView};
use crate::components::*;
use crate::resources::Give;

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
#[serde(rename_all = "camelCase")]
pub struct StockBlockPlanView {
    pub keep: StockKeepView,
    pub imports: Vec<TradeLinkRefView>,
    pub exports: Vec<TradeLinkRefView>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StockPlanView {
    pub blocks: Vec<StockBlockPlanView>,
    pub shared: Vec<TradeLinkRefView>,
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
pub struct TradeLinkView {
    pub kind: &'static str,
    pub town: TownChoiceView,
    pub today: u32,
    pub moved: u32,
    pub money: Option<MoneyView>,
    pub short: &'static str,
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
    pub trades: bool,
    pub plan: StockPlanView,
    pub blocks: Vec<StockBlockView>,
    pub shared: u32,
    pub shared_exports: Vec<TradeLinkView>,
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
                    })
                })
                .collect::<Option<Vec<_>>>()?,
            shared: links(&plan.shared)?,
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
            })
        };
        let links = |list: &[TradeLink], outs: &[LinkOutcome], import: bool| -> Vec<TradeLinkView> {
            list.iter().enumerate().filter_map(|(i, &l)| link_view(l, outs.get(i), import)).collect()
        };
        let need = town_need(world, town, resource);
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
            trades: town_trades(world, town),
            plan: StockPlanView::of(world, &plan)?,
            blocks,
            shared: outcome.shared.min(held),
            shared_exports: links(&plan.shared, &outcome.shared_exports, false),
            offers,
            asks,
            towns,
            ports,
        })
    }
}

pub(crate) fn first_kingdom(world: &mut World) -> Option<Entity> {
    let mut kingdoms = world.query::<(Entity, &KingdomName)>();
    kingdoms.iter(world).min_by(|a, b| a.1.0.cmp(&b.1.0)).map(|(k, _)| k)
}
