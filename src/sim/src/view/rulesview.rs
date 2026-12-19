use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

use super::{KingdomRefView, MoneyView, ResourceRefView, TownRefView};
use crate::components::*;
use crate::resources::Give;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RuleView {
    #[serde(rename_all = "camelCase")]
    Reserve { days: u32, import_from: Vec<String>, buy_from: Vec<String>, buy_at: Vec<String> },
    SupplyTown { towns: Vec<String> },
    SellToTown { towns: Vec<String> },
    Export { towns: Vec<String> },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TownChoiceView {
    pub id: String,
    pub name: String,
    pub kingdom: String,
    pub port: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleChoicesView {
    pub own_towns: Vec<TownChoiceView>,
    pub foreign_towns: Vec<TownChoiceView>,
    pub ports: Vec<TownChoiceView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceRulesView {
    pub kingdom: KingdomRefView,
    pub resource: ResourceRefView,
    pub kingdoms: Vec<KingdomRefView>,
    pub resources: Vec<ResourceSummaryView>,
    pub days: u32,
    pub max_days: u32,
    pub towns: Vec<TownRulesView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TownTradeView {
    pub id: String,
    pub name: String,
    pub days: u32,
    pub max_days: u32,
    pub goods: Vec<TownRulesView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceSummaryView {
    pub id: String,
    pub name: String,
    pub held: u32,
    pub need_a_day: u32,
    pub short: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TownRulesView {
    pub id: String,
    pub name: String,
    pub resource: ResourceRefView,
    pub made: u32,
    pub used: u32,
    pub held: u32,
    pub need_a_day: u32,
    pub reserve: u32,
    pub trades: bool,
    pub short: bool,
    pub choices: RuleChoicesView,
    pub rules: Vec<RuleView>,
    pub links: Vec<Vec<Vec<bool>>>,
    pub outcomes: Vec<RuleOutcomeView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleOutcomeView {
    pub wanted: u32,
    pub met: u32,
    pub ordered: u32,
    pub incoming: u32,
    pub short: &'static str,
    pub moved: u32,
    pub money: Option<MoneyView>,
}

impl RuleView {
    pub fn of(world: &World, rule: &StockRule) -> Option<Self> {
        let ids = |towns: &[Entity]| towns.iter().map(|&t| world.get::<SettlementId>(t).map(|id| id.0.clone())).collect::<Option<Vec<_>>>();
        Some(match rule {
            StockRule::Reserve { days, import_from, buy_from, buy_at } => {
                RuleView::Reserve { days: *days, import_from: ids(import_from)?, buy_from: ids(buy_from)?, buy_at: ids(buy_at)? }
            }
            StockRule::SupplyTown(towns) => RuleView::SupplyTown { towns: ids(towns)? },
            StockRule::SellToTown(towns) => RuleView::SellToTown { towns: ids(towns)? },
            StockRule::Export(towns) => RuleView::Export { towns: ids(towns)? },
        })
    }

    fn list(world: &World, rules: &[StockRule]) -> Vec<Self> {
        rules.iter().filter_map(|r| Self::of(world, r)).collect()
    }
}

pub fn shortfall_name(short: TradeShortfall) -> &'static str {
    match short {
        TradeShortfall::None => "none",
        TradeShortfall::NoTradingHall => "noTradingHall",
        TradeShortfall::NoTowns => "noTowns",
        TradeShortfall::NoSource => "noSource",
        TradeShortfall::CantPay => "cantPay",
        TradeShortfall::NoSurplus => "noSurplus",
        TradeShortfall::NobodyShort => "nobodyShort",
        TradeShortfall::NoPact => "noPact",
        TradeShortfall::NoPort => "noPort",
        TradeShortfall::PortFull => "portFull",
    }
}

fn gives(rule: &StockRule, to: Entity, give: &Give) -> bool {
    let kind = matches!(
        (rule, give),
        (StockRule::SupplyTown(_), Give::Supply) | (StockRule::SellToTown(_), Give::Sell) | (StockRule::Export(_), Give::Export(_))
    );
    kind && rule.gives_to().contains(&to)
}

fn supplies(rule: &StockRule) -> Option<&Vec<Entity>> {
    if let StockRule::SupplyTown(towns) = rule { Some(towns) } else { None }
}

fn sells(rule: &StockRule) -> Option<&Vec<Entity>> {
    if let StockRule::SellToTown(towns) = rule { Some(towns) } else { None }
}

fn imports(rule: &StockRule) -> Option<&Vec<Entity>> {
    if let StockRule::Reserve { import_from, .. } = rule { Some(import_from) } else { None }
}

fn buys(rule: &StockRule) -> Option<&Vec<Entity>> {
    if let StockRule::Reserve { buy_from, .. } = rule { Some(buy_from) } else { None }
}

fn rule_links(world: &World, town: Entity, resource: Entity, rules: &[StockRule]) -> Vec<Vec<Vec<bool>>> {
    let back = |other: Entity, pick: fn(&StockRule) -> Option<&Vec<Entity>>| {
        world.get::<SettlementRules>(other).and_then(|r| r.0.get(&resource)).is_some_and(|list| list.iter().filter_map(pick).any(|t| t.contains(&town)))
    };
    let answered = |towns: &[Entity], pick: fn(&StockRule) -> Option<&Vec<Entity>>| towns.iter().map(|&t| back(t, pick)).collect::<Vec<_>>();
    rules
        .iter()
        .map(|rule| match rule {
            StockRule::Reserve { import_from, buy_from, buy_at, .. } => vec![answered(import_from, supplies), answered(buy_from, sells), vec![true; buy_at.len()]],
            StockRule::SupplyTown(towns) => vec![answered(towns, imports)],
            StockRule::SellToTown(towns) => vec![answered(towns, buys)],
            StockRule::Export(towns) => vec![vec![true; towns.len()]],
        })
        .collect()
}

fn has_port(world: &World, settlement: Entity) -> bool {
    world.get::<SettlementBuildings>(settlement).into_iter().flat_map(|bs| bs.iter()).any(|b| world.get::<BuildingPortHold>(b).is_some())
}

fn rule_choices(world: &World, town: Entity, everyone: &[Entity]) -> RuleChoicesView {
    let kingdom_of = |t: Entity| world.get::<SettlementKingdom>(t).map(|k| k.0);
    let ours = |t: Entity| kingdom_of(t).is_some() && kingdom_of(t) == kingdom_of(town);
    let mut all: Vec<(Entity, TownChoiceView)> = everyone
        .iter()
        .filter_map(|&t| {
            let tref = TownRefView::of(world, t)?;
            let kingdom = kingdom_of(t).and_then(|k| world.get::<KingdomName>(k)).map_or(String::new(), |n| n.0.clone());
            Some((t, TownChoiceView { id: tref.id, name: tref.name, kingdom, port: has_port(world, t) }))
        })
        .collect();
    all.sort_by(|(a, x), (b, y)| (!ours(*a), &x.kingdom, &x.name).cmp(&(!ours(*b), &y.kingdom, &y.name)));
    let pick = |keep: &dyn Fn(Entity, &TownChoiceView) -> bool| all.iter().filter(|(t, c)| keep(*t, c)).map(|(_, c)| c.clone()).collect();
    RuleChoicesView {
        own_towns: pick(&|t, _| t != town && ours(t)),
        foreign_towns: pick(&|t, _| !ours(t)),
        ports: pick(&|_, c| c.port),
    }
}

fn find<T: Component>(world: &mut World, id: &str, of: impl Fn(&T) -> &str) -> Option<Entity> {
    let mut query = world.query::<(Entity, &T)>();
    query.iter(world).find(|(_, t)| of(t) == id).map(|(e, _)| e)
}

pub(crate) fn keeper(world: &World, settlement: Entity) -> Option<Entity> {
    world.get::<SettlementBuildings>(settlement)?.iter().find(|&b| world.get::<BuildingKeeper>(b).is_some())
}

pub(crate) fn town_held(world: &World, settlement: Entity, resource: Entity) -> u32 {
    world
        .get::<SettlementBuildings>(settlement)
        .into_iter()
        .flat_map(|bs| bs.iter())
        .filter_map(|b| world.get::<BuildingStockpile>(b))
        .map(|s| s.get(resource))
        .sum()
}

pub(crate) fn town_need(world: &World, settlement: Entity, resource: Entity) -> u32 {
    keeper(world, settlement).and_then(|k| world.get::<BuildingNeeds>(k)).and_then(|n| n.total().get(&resource).copied()).unwrap_or(0)
}

fn town_trades(world: &World, settlement: Entity) -> bool {
    world.get::<SettlementBuildings>(settlement).into_iter().flat_map(|bs| bs.iter()).any(|b| {
        let hall = world.get::<BuildingOfKind>(b).is_some_and(|k| world.get::<BuildingKindTradingHall>(k.0).is_some());
        hall && world.get::<BuildingEnabled>(b).is_some_and(|e| e.0) && world.get::<BuildingStaff>(b).is_some_and(|s| s.share() > 0.0)
    })
}

fn made_and_used(world: &World, settlement: Entity, resource: Entity, days: usize) -> (u32, u32) {
    let (mut made, mut used) = (0, 0);
    for b in world.get::<SettlementBuildings>(settlement).into_iter().flat_map(|bs| bs.iter()) {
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
    world
        .get::<SettlementRuleOutcomes>(town)
        .and_then(|o| o.0.get(&resource))
        .is_some_and(|list| list.iter().any(|o| o.short != TradeShortfall::None && o.wanted > o.met))
}

fn covered_days(world: &World, towns: &[Entity], range: usize) -> u32 {
    towns.iter().filter_map(|&t| world.get::<SettlementTrades>(t)).map(|t| t.last(range).count() as u32).max().unwrap_or(0)
}

impl TownRulesView {
    pub fn of(world: &World, town: Entity, resource: Entity, range: usize) -> Option<Self> {
        let tref = TownRefView::of(world, town)?;
        let rules = world.get::<SettlementRules>(town).and_then(|r| r.0.get(&resource)).cloned().unwrap_or_default();
        let (made, used) = made_and_used(world, town, resource, range);
        let results = world.get::<SettlementRuleOutcomes>(town).and_then(|o| o.0.get(&resource)).cloned().unwrap_or_default();
        let mut received = (0u32, 0u64);
        let mut sent: BTreeMap<usize, (u32, u64)> = BTreeMap::new();
        for day in world.get::<SettlementTrades>(town).into_iter().flat_map(|t| t.last(range)) {
            for (&(_, flow), amount) in day.iter().filter(|((r, _), _)| *r == resource) {
                match flow {
                    TradeFlow::Received { .. } => {
                        received.0 += amount.goods;
                        received.1 += amount.money;
                    }
                    TradeFlow::Sent { to, give } => {
                        if let Some(i) = rules.iter().position(|rule| gives(rule, to, &give)) {
                            let s = sent.entry(i).or_default();
                            s.0 += amount.goods;
                            s.1 += amount.money;
                        }
                    }
                }
            }
        }
        let outcomes = rules
            .iter()
            .enumerate()
            .map(|(i, rule)| {
                let o = results.get(i).copied().unwrap_or_default();
                let (moved, money) = match rule {
                    StockRule::Reserve { .. } => received,
                    _ => sent.get(&i).copied().unwrap_or_default(),
                };
                RuleOutcomeView {
                    wanted: o.wanted,
                    met: o.met,
                    ordered: o.ordered,
                    incoming: o.incoming,
                    short: shortfall_name(o.short),
                    moved,
                    money: (money > 0).then(|| MoneyView::of_sum(world, money as f64)).flatten(),
                }
            })
            .collect();
        Some(TownRulesView {
            id: tref.id,
            name: tref.name,
            resource: ResourceRefView::of(world, resource)?,
            made,
            used,
            held: town_held(world, town, resource),
            need_a_day: town_need(world, town, resource),
            reserve: keeper(world, town).and_then(|k| world.get::<BuildingReserves>(k)).and_then(|r| r.0.get(&resource).copied()).unwrap_or(0),
            trades: town_trades(world, town),
            short: town_short(world, town, resource),
            choices: rule_choices(world, town, &all_settlements(world)),
            rules: RuleView::list(world, &rules),
            links: rule_links(world, town, resource, &rules),
            outcomes,
        })
    }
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

impl TownTradeView {
    pub fn of(world: &mut World, settlement_id: &str, days: u32) -> Option<Self> {
        let town = find::<SettlementId>(world, settlement_id, |s| &s.0)?;
        let resources = sorted_resources(world);
        let world = &*world;
        let tref = TownRefView::of(world, town)?;
        Some(TownTradeView {
            id: tref.id,
            name: tref.name,
            days: covered_days(world, &[town], days as usize),
            max_days: world.resource::<crate::resources::Calendar>().year_days(),
            goods: resources.iter().filter_map(|&r| TownRulesView::of(world, town, r, days as usize)).collect(),
        })
    }
}

impl ResourceRulesView {
    pub fn of(world: &mut World, kingdom_id: &str, resource_id: &str, days: u32) -> Option<Self> {
        let mut all_kingdoms = world.query_filtered::<Entity, With<KingdomId>>();
        let kingdom_list: Vec<Entity> = all_kingdoms.iter(world).collect();
        let resource_list = sorted_resources(world);
        let kingdom = match find::<KingdomId>(world, kingdom_id, |k| &k.0) {
            Some(k) => k,
            None => first_kingdom(world)?,
        };
        let resource = match find::<ResourceId>(world, resource_id, |r| &r.0) {
            Some(r) => r,
            None => *resource_list.first()?,
        };
        let world = &*world;

        let mut towns: Vec<Entity> = world.get::<KingdomSettlements>(kingdom).map(|s| s.settlements().to_vec()).unwrap_or_default();
        towns.sort_by_key(|&t| world.get::<SettlementName>(t).map(|n| n.0.clone()));
        let resources = resource_list
            .iter()
            .filter_map(|&r| {
                let rref = ResourceRefView::of(world, r)?;
                Some(ResourceSummaryView {
                    id: rref.id,
                    name: rref.name,
                    held: towns.iter().map(|&t| town_held(world, t, r)).sum(),
                    need_a_day: towns.iter().map(|&t| town_need(world, t, r)).sum(),
                    short: towns.iter().any(|&t| town_short(world, t, r)),
                })
            })
            .collect();

        let mut kingdoms: Vec<KingdomRefView> = kingdom_list.iter().filter_map(|&k| KingdomRefView::of(world, k)).collect();
        kingdoms.sort_by(|a, b| a.name.cmp(&b.name));
        Some(ResourceRulesView {
            kingdom: KingdomRefView::of(world, kingdom)?,
            resource: ResourceRefView::of(world, resource)?,
            kingdoms,
            resources,
            days: covered_days(world, &towns, days as usize),
            max_days: world.resource::<crate::resources::Calendar>().year_days(),
            towns: towns.iter().filter_map(|&t| TownRulesView::of(world, t, resource, days as usize)).collect(),
        })
    }
}

pub(crate) fn first_kingdom(world: &mut World) -> Option<Entity> {
    let mut kingdoms = world.query::<(Entity, &KingdomName)>();
    kingdoms.iter(world).min_by(|a, b| a.1.0.cmp(&b.1.0)).map(|(k, _)| k)
}
