//! The action log as the UI sees it (`get_action_log`): what happened on one land, newest first.

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use crate::messages::Action;
use crate::resources::{ActionLog, Calendar};
use super::{CoinsView, KingdomRefView, ResourceAmountView};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionLogEntryView {
    pub year: i32,
    pub month: u32,
    pub month_name: String,
    pub day: u32,
    pub land_id: String,
    /// The kingdom holding the settlement then; `None` if unclaimed.
    pub kingdom: Option<KingdomRefView>,
    pub settlement_id: String,
    /// The name of the building's kind (e.g. "Farm").
    pub building: String,
    pub kind: ActionKindView,
    pub goods: Vec<ResourceAmountView>,
    /// For `delivered` and `supplied`: the name of the building the goods went to.
    pub to: Option<String>,
    /// For `shipped`: the name of the town the goods went to; for `received`, the one they came
    /// from.
    pub other_settlement: Option<String>,
    /// For `sold` and `bought`: the name of the other kingdom (`None`: overseas).
    pub other_kingdom: Option<String>,
    /// The money paid, for trade, wages and what the market sold.
    pub money: Option<Vec<CoinsView>>,
    /// For `hired` and `letGo`: how many extra workers.
    pub workers: Option<u32>,
    /// For `built`: how many buildings.
    pub count: Option<u32>,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ActionKindView {
    Consumed,
    Produced,
    Rotted,
    Paid,
    Hired,
    LetGo,
    Retailed,
    Delivered,
    Supplied,
    Built,
    Shipped,
    Received,
    Sold,
    Bought,
}

impl ActionLogEntryView {
    /// What happened on the land with id `land_id`, newest first, at most `limit` entries.
    pub fn of_land(world: &mut World, land_id: &str, limit: usize) -> Vec<Self> {
        let mut lands = world.query::<(Entity, &LandId)>();
        let Some(land) = lands.iter(world).find(|(_, id)| id.0 == land_id).map(|(e, _)| e) else { return Vec::new() };
        let world = &*world;
        let building_name = |b: Entity| -> Option<String> {
            let kind = world.get::<BuildingOfKind>(b)?.0;
            Some(world.get::<BuildingKindName>(kind)?.0.clone())
        };
        let settlement_name = |s: Entity| world.get::<SettlementName>(s).map(|n| n.0.clone());
        let kingdom_name = |k: Entity| world.get::<KingdomName>(k).map(|n| n.0.clone());
        let calendar = world.resource::<Calendar>();
        let nothing = Vec::new();
        world
            .resource::<ActionLog>()
            .iter()
            .rev()
            .filter(|e| e.land == land)
            .take(limit)
            .filter_map(|e| {
                let (kind, goods, to, other_settlement) = match &e.action {
                    Action::Consumed(g) => (ActionKindView::Consumed, g, None, None),
                    Action::Produced(g) => (ActionKindView::Produced, g, None, None),
                    Action::Rotted(g) => (ActionKindView::Rotted, g, None, None),
                    Action::Paid { .. } => (ActionKindView::Paid, &nothing, None, None),
                    Action::Hired { .. } => (ActionKindView::Hired, &nothing, None, None),
                    Action::LetGo { .. } => (ActionKindView::LetGo, &nothing, None, None),
                    Action::Retailed { goods, .. } => (ActionKindView::Retailed, goods, None, None),
                    Action::Delivered { to, goods } => (ActionKindView::Delivered, goods, building_name(*to), None),
                    Action::Supplied { to, goods } => (ActionKindView::Supplied, goods, building_name(*to), None),
                    Action::Built { .. } => (ActionKindView::Built, &nothing, None, None),
                    Action::Shipped { to, goods } => (ActionKindView::Shipped, goods, None, settlement_name(*to)),
                    Action::Received { from, goods } => (ActionKindView::Received, goods, None, settlement_name(*from)),
                    Action::Sold { goods, .. } => (ActionKindView::Sold, goods, None, None),
                    Action::Bought { goods, .. } => (ActionKindView::Bought, goods, None, None),
                };
                let (other_kingdom, money) = match e.action {
                    Action::Sold { to: other, money, .. } | Action::Bought { from: other, money, .. } => {
                        (other.and_then(kingdom_name), Some(CoinsView::of_sum(world, money)))
                    }
                    Action::Paid { money } | Action::Retailed { money, .. } => (None, Some(CoinsView::of_sum(world, money))),
                    _ => (None, None),
                };
                Some(ActionLogEntryView {
                    year: e.date.year,
                    month: e.date.month,
                    month_name: calendar.month(e.date.month).map(|m| m.name.clone()).unwrap_or_default(),
                    day: e.date.day,
                    land_id: land_id.to_string(),
                    kingdom: e.kingdom.and_then(|k| KingdomRefView::of(world, k)),
                    settlement_id: world.get::<SettlementId>(e.settlement)?.0.clone(),
                    building: building_name(e.building)?,
                    kind,
                    goods: goods.iter().filter_map(|a| ResourceAmountView::of(world, a.resource, a.amount)).collect(),
                    to,
                    other_settlement,
                    other_kingdom,
                    money,
                    workers: match e.action {
                        Action::Hired { workers } | Action::LetGo { workers } => Some(workers),
                        _ => None,
                    },
                    count: match e.action {
                        Action::Built { count } => Some(count),
                        _ => None,
                    },
                })
            })
            .collect()
    }
}
