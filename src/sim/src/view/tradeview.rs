//! Trade between towns, for the Trade screen and the Trading Hall (`get_trade`): every agreement and every wagon.

use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use serde::Serialize;

use super::{CoinsView, MoneyView, ResourceAmountView, ResourceRefView};
use crate::components::*;
use crate::resources::Routes;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeView {
    /// By id.
    pub agreements: Vec<AgreementView>,
    /// By home town, then number.
    pub wagons: Vec<WagonView>,
    /// What one of each good costs a kingdom that buys it from another, by id.
    pub prices: Vec<ResourcePriceView>,
}

/// What one of a good costs, in the most valuable coin.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourcePriceView {
    pub id: String,
    pub price: MoneyView,
}

/// A short reference to a settlement.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TownRefView {
    pub id: String,
    pub name: String,
}

/// One town sending another an amount of a good each day.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgreementView {
    pub id: String,
    pub from: TownRefView,
    pub to: TownRefView,
    pub resource: ResourceRefView,
    /// Whether it is an export, sent to the port in `to` to be sold overseas.
    pub export: bool,
    /// For a one-time shipment: how much it sends (also its `rate`) and how much of it came so far. `None` for a
    /// standing agreement.
    pub once: Option<OnceView>,
    /// How much is agreed a day.
    pub rate: u32,
    /// How much came in a day, on average over the last `days` days.
    pub delivered_a_day: f32,
    /// How many days `delivered_a_day` covers: since it was made, up to a month.
    pub days: u32,
    /// How many days the quickest way takes (0 for an export from the port's own town); `None` if no road leads there.
    pub days_away: Option<u32>,
    /// What is owed that no wagon has taken on yet.
    pub owed: u32,
    /// What wagons carry for it now.
    pub in_transit: u32,
    /// Why less comes in than agreed, as of today: "none", "sourceShort", "noWagons", "noRoad", "unpaid" or "portFull".
    pub shortfall: &'static str,
    /// What the receiving kingdom pays for a day of it (for a one-time shipment, for all of it), if the towns are of two
    /// kingdoms; `None` within one, and for exports.
    pub cost_a_day: Option<Vec<CoinsView>>,
}

/// A one-time shipment's amount and how much of it came.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OnceView {
    pub amount: u32,
    pub delivered: u32,
}

/// An ox-wagon of a Carters' Yard.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WagonView {
    /// `"<home id>#<number>"`.
    pub id: String,
    pub number: u32,
    pub home: TownRefView,
    pub capacity: u32,
    /// "home", "out" (on the way to `town`) or "back" (on the way home from `town`).
    pub place: &'static str,
    /// The other end of its trip; `None` at home.
    pub town: Option<TownRefView>,
    /// The day of the trip it is on, out of `days`; 0 at home.
    pub day: u32,
    pub days: u32,
    /// What it carries now, in `resources.ron` order.
    pub cargo: Vec<ResourceAmountView>,
    /// Its last trips, oldest first.
    pub legs: Vec<WagonLegView>,
}

/// One trip of a wagon from a town to the next, and how full it went.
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
    pub fn of_world(world: &mut World) -> Self {
        // What every wagon carries for each agreement.
        let mut wagons = world.query::<(&WagonHome, &WagonNumber, &WagonCapacity, &WagonCargo, &WagonTrip, &WagonLegs)>();
        let mut in_transit: BTreeMap<Entity, u32> = BTreeMap::new();
        for (.., cargo, _, _) in wagons.iter(world) {
            for load in &cargo.0 {
                *in_transit.entry(load.agreement).or_default() += load.amount;
            }
        }

        let mut resources = world.query::<(&ResourceId, &ResourcePrice)>();

        // The agreements.
        let mut query = world.query::<(
            Entity,
            &AgreementId,
            &AgreementFrom,
            &AgreementTo,
            &AgreementGood,
            &AgreementRate,
            &AgreementOwed,
            &AgreementDeliveries,
            &AgreementShortfall,
            Has<AgreementExport>,
            Option<&AgreementOnce>,
        )>();
        let world = &*world;
        let routes = world.resource::<Routes>();
        let mut agreements: Vec<AgreementView> = query
            .iter(world)
            .filter_map(|(agreement, id, from, to, good, rate, owed, deliveries, shortfall, export, once)| {
                let kingdom = |s: Entity| world.get::<SettlementKingdom>(s).map(|k| k.0);
                let foreign = !export && kingdom(from.0).is_some() && kingdom(to.0).is_some() && kingdom(from.0) != kingdom(to.0);
                let price = world.get::<ResourcePrice>(good.0).map_or(0, |p| p.0);
                Some(AgreementView {
                    id: id.0.clone(),
                    from: TownRefView::of(world, from.0)?,
                    to: TownRefView::of(world, to.0)?,
                    resource: ResourceRefView::of(world, good.0)?,
                    export,
                    once: once.map(|o| OnceView { amount: o.amount, delivered: o.delivered }),
                    rate: rate.0,
                    delivered_a_day: deliveries.a_day(),
                    days: deliveries.0.len() as u32,
                    days_away: if from.0 == to.0 { Some(0) } else { routes.days(from.0, to.0) },
                    owed: owed.0,
                    in_transit: in_transit.get(&agreement).copied().unwrap_or(0),
                    shortfall: match shortfall {
                        AgreementShortfall::None => "none",
                        AgreementShortfall::SourceShort => "sourceShort",
                        AgreementShortfall::NoWagons => "noWagons",
                        AgreementShortfall::NoRoad => "noRoad",
                        AgreementShortfall::Unpaid => "unpaid",
                        AgreementShortfall::PortFull => "portFull",
                    },
                    cost_a_day: foreign.then(|| CoinsView::of_sum(world, price * rate.0 as u64)),
                })
            })
            .collect();
        agreements.sort_by(|a, b| a.id.cmp(&b.id));

        // The wagons.
        let name = |s: Entity| world.get::<SettlementName>(s).map_or_else(String::new, |n| n.0.clone());
        let mut list: Vec<WagonView> = wagons
            .iter(world)
            .filter_map(|(home, number, capacity, cargo, trip, legs)| {
                let home = TownRefView::of(world, home.0)?;
                let (place, town, day, days) = match trip {
                    WagonTrip::Home => ("home", None, 0, 0),
                    WagonTrip::Out { to, day, days, .. } => ("out", TownRefView::of(world, *to), *day, *days),
                    WagonTrip::Back { from, day, days, .. } => ("back", TownRefView::of(world, *from), *day, *days),
                };
                let mut goods: BTreeMap<Entity, u32> = BTreeMap::new();
                for load in &cargo.0 {
                    *goods.entry(load.resource).or_default() += load.amount;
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

        // What one of each good costs.
        let mut prices: Vec<ResourcePriceView> = resources
            .iter(world)
            .filter_map(|(id, price)| Some(ResourcePriceView { id: id.0.clone(), price: MoneyView::of_sum(world, price.0 as f64)? }))
            .collect();
        prices.sort_by(|a, b| a.id.cmp(&b.id));

        TradeView { agreements, wagons: list, prices }
    }
}
