use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use serde::Serialize;

use super::{KingdomRefView, MoneyView, ResourceAmountView, ResourceRefView};
use crate::components::*;
use crate::resources::Give;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeView {
    pub kingdom: KingdomRefView,
    pub kingdoms: Vec<KingdomRefView>,
    pub partners: Vec<PartnerView>,
    pub flows: Vec<FlowView>,
    pub wagons: Vec<WagonView>,
    pub days: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PartnerView {
    pub id: String,
    pub name: String,
    pub pact: bool,
    pub bought: Option<MoneyView>,
    pub sold: Option<MoneyView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FlowView {
    pub from: TownRefView,
    pub to: TownRefView,
    pub resource: ResourceRefView,
    pub how: &'static str,
    pub goods: u32,
    pub money: Option<MoneyView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TownRefView {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WagonView {
    pub id: String,
    pub number: u32,
    pub home: TownRefView,
    pub capacity: u32,
    pub place: &'static str,
    pub town: Option<TownRefView>,
    pub day: u32,
    pub days: u32,
    pub cargo: Vec<ResourceAmountView>,
    pub legs: Vec<WagonLegView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WagonLegView {
    pub from: String,
    pub to: String,
    pub loaded: u32,
}

impl TownRefView {
    pub fn of(world: &World, settlement: Entity) -> Option<Self> {
        let s = world.get_entity(settlement).ok()?;
        Some(TownRefView { id: s.get::<SettlementId>()?.0.clone(), name: s.get::<SettlementName>()?.0.clone() })
    }
}

impl TradeView {
    pub fn of_kingdom(world: &mut World, kingdom_id: &str, days: u32) -> Option<Self> {
        let mut kingdoms = world.query::<(Entity, &KingdomId)>();
        let all: Vec<(Entity, String)> = kingdoms.iter(world).map(|(k, id)| (k, id.0.clone())).collect();
        let kingdom = match all.iter().find(|(_, id)| id == kingdom_id) {
            Some(&(k, _)) => k,
            None => super::stockview::first_kingdom(world)?,
        };
        let mut wagons = world.query::<(&WagonHome, &WagonNumber, &WagonCapacity, &WagonCargo, &WagonTrip, &WagonLegs)>();
        let mut settlements = world.query::<(Entity, &SettlementTrades)>();
        let world = &*world;
        let kingdom_of = |s: Entity| world.get::<SettlementKingdom>(s).map(|k| k.0);

        let mut flows: BTreeMap<(Entity, Entity, Entity, &'static str), (u32, u64)> = BTreeMap::new();
        let mut bought: BTreeMap<Entity, u64> = BTreeMap::new();
        let mut sold: BTreeMap<Entity, u64> = BTreeMap::new();
        for (town, trades) in settlements.iter(world) {
            for day in trades.last(days as usize) {
                for (&(resource, flow), amount) in day {
                    let (from, to, give) = match flow {
                        TradeFlow::Sent { to, give } => (town, to, give),
                        TradeFlow::Received { from, give: give @ Give::Overseas(_) } => (from, town, give),
                        TradeFlow::Received { .. } => continue,
                    };
                    if kingdom_of(from) != Some(kingdom) && kingdom_of(to) != Some(kingdom) {
                        continue;
                    }
                    let how = match give {
                        Give::Export(_) => "export",
                        Give::Overseas(_) | Give::Landed(_) => "overseas",
                        _ if kingdom_of(from) != kingdom_of(to) => "sale",
                        _ => "supply",
                    };
                    let f = flows.entry((from, to, resource, how)).or_default();
                    f.0 += amount.goods;
                    f.1 += amount.money;
                    if how == "sale" {
                        if kingdom_of(from) == Some(kingdom) {
                            *sold.entry(kingdom_of(to).unwrap_or(to)).or_default() += amount.money;
                        } else {
                            *bought.entry(kingdom_of(from).unwrap_or(from)).or_default() += amount.money;
                        }
                    }
                }
            }
        }
        let money = |sum: u64| (sum > 0).then(|| MoneyView::of_sum(world, sum as f64)).flatten();
        let mut flow_list: Vec<FlowView> = flows
            .into_iter()
            .filter(|(_, (goods, money))| *goods > 0 || *money > 0)
            .filter_map(|((from, to, resource, how), (goods, sum))| {
                Some(FlowView { from: TownRefView::of(world, from)?, to: TownRefView::of(world, to)?, resource: ResourceRefView::of(world, resource)?, how, goods, money: money(sum) })
            })
            .collect();
        flow_list.sort_by(|a, b| b.goods.cmp(&a.goods));

        let pacts = world.get::<KingdomPacts>(kingdom).cloned().unwrap_or_default();
        let mut partners: Vec<PartnerView> = all
            .iter()
            .filter(|&&(k, _)| k != kingdom)
            .filter_map(|&(k, _)| {
                let r = KingdomRefView::of(world, k)?;
                Some(PartnerView { id: r.id, name: r.name, pact: pacts.0.contains(&k), bought: money(bought.get(&k).copied().unwrap_or(0)), sold: money(sold.get(&k).copied().unwrap_or(0)) })
            })
            .collect();
        partners.sort_by(|a, b| a.name.cmp(&b.name));
        let mut kingdom_refs: Vec<KingdomRefView> = all.iter().filter_map(|&(k, _)| KingdomRefView::of(world, k)).collect();
        kingdom_refs.sort_by(|a, b| a.name.cmp(&b.name));

        let name = |s: Entity| world.get::<SettlementName>(s).map_or_else(String::new, |n| n.0.clone());
        let mut list: Vec<WagonView> = wagons
            .iter(world)
            .filter(|(home, ..)| kingdom_of(home.0) == Some(kingdom))
            .filter_map(|(home, number, capacity, cargo, trip, legs)| {
                let home = TownRefView::of(world, home.0)?;
                let (place, town, day, days) = match trip {
                    WagonTrip::Home => ("home", None, 0, 0),
                    WagonTrip::Out { to, day, days, .. } => ("out", TownRefView::of(world, *to), *day, *days),
                    WagonTrip::Back { from, day, days, .. } => ("back", TownRefView::of(world, *from), *day, *days),
                };
                let mut goods: BTreeMap<Entity, u32> = BTreeMap::new();
                for load in &cargo.0 {
                    *goods.entry(load.order.resource).or_default() += load.amount;
                }
                Some(WagonView {
                    id: format!("{}#{}", home.id, number.0),
                    number: number.0,
                    home,
                    capacity: capacity.0,
                    place,
                    town,
                    day,
                    days,
                    cargo: ResourceAmountView::listed(world, &goods),
                    legs: legs.0.iter().map(|l| WagonLegView { from: name(l.from), to: name(l.to), loaded: l.loaded }).collect(),
                })
            })
            .collect();
        list.sort_by(|a, b| a.home.name.cmp(&b.home.name).then(a.number.cmp(&b.number)));

        let covered = settlements.iter(world).map(|(_, t)| t.last(days as usize).count() as u32).max().unwrap_or(0);
        Some(TradeView { kingdom: KingdomRefView::of(world, kingdom)?, kingdoms: kingdom_refs, partners, flows: flow_list, wagons: list, days: covered })
    }
}
