use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

use super::{KingdomRefView, MoneyView, ResourceRefView, TownRefView};
use crate::components::*;
use crate::resources::Give;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RuleView {
    Reserve { days: u32, import: bool },
    SupplyTown { town: String },
    SupplyKingdom,
    SellToPartners,
    Export,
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
    pub supply_targets: Vec<TownRefView>,
    pub rules: Vec<RuleView>,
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
        Some(match *rule {
            StockRule::Reserve { days, import } => RuleView::Reserve { days, import },
            StockRule::SupplyTown(town) => RuleView::SupplyTown { town: world.get::<SettlementId>(town)?.0.clone() },
            StockRule::SupplyKingdom => RuleView::SupplyKingdom,
            StockRule::SellToPartners => RuleView::SellToPartners,
            StockRule::Export => RuleView::Export,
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
        TradeShortfall::ImportOff => "importOff",
        TradeShortfall::NoSource => "noSource",
        TradeShortfall::CantPay => "cantPay",
        TradeShortfall::NoSurplus => "noSurplus",
        TradeShortfall::NobodyShort => "nobodyShort",
        TradeShortfall::NoPort => "noPort",
        TradeShortfall::PortFull => "portFull",
    }
}

fn gives(rule: &StockRule, give: &Give) -> bool {
    match (rule, give) {
        (StockRule::SupplyTown(a), Give::Town(b)) => a == b,
        (StockRule::SupplyKingdom, Give::Kingdom) => true,
        (StockRule::SellToPartners, Give::Partners) => true,
        (StockRule::Export, Give::Export(_)) => true,
        _ => false,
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
                    TradeFlow::Sent { give, .. } => {
                        if let Some(i) = rules.iter().position(|rule| gives(rule, &give)) {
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
        let kingdom = world.get::<SettlementKingdom>(town).map(|k| k.0);
        let mut supply_targets: Vec<TownRefView> = kingdom
            .and_then(|k| world.get::<KingdomSettlements>(k))
            .into_iter()
            .flat_map(|s| s.settlements().iter().copied())
            .filter(|&t| t != town)
            .filter_map(|t| TownRefView::of(world, t))
            .collect();
        supply_targets.sort_by(|a, b| a.name.cmp(&b.name));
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
            supply_targets,
            rules: RuleView::list(world, &rules),
            outcomes,
        })
    }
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
