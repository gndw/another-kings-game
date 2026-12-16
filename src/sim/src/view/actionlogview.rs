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
    /// The money paid, for wages, what the market sold and goods bought from another kingdom.
    pub money: Option<Vec<CoinsView>>,
    /// The name of the other town, for goods sent to it or brought from it.
    pub town: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ActionKindView {
    Consumed,
    Produced,
    Rotted,
    Paid,
    Retailed,
    Exported,
    Imported,
    Shipped,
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
        let calendar = world.resource::<Calendar>();
        let nothing = Vec::new();
        world
            .resource::<ActionLog>()
            .iter()
            .rev()
            .filter(|e| e.land == land)
            .take(limit)
            .filter_map(|e| {
                let (kind, goods) = match &e.action {
                    Action::Consumed(g) => (ActionKindView::Consumed, g),
                    Action::Produced(g) => (ActionKindView::Produced, g),
                    Action::Rotted(g) => (ActionKindView::Rotted, g),
                    Action::Paid { .. } => (ActionKindView::Paid, &nothing),
                    Action::Retailed { goods, .. } => (ActionKindView::Retailed, goods),
                    Action::Exported { goods, .. } => (ActionKindView::Exported, goods),
                    Action::Imported { goods, .. } => (ActionKindView::Imported, goods),
                    Action::Shipped { goods, .. } => (ActionKindView::Shipped, goods),
                };
                let money = match e.action {
                    Action::Paid { money } | Action::Retailed { money, .. } | Action::Shipped { money, .. } => Some(CoinsView::of_sum(world, money)),
                    Action::Imported { money, .. } if money > 0 => Some(CoinsView::of_sum(world, money)),
                    _ => None,
                };
                let town = match e.action {
                    Action::Exported { to: town, .. } | Action::Imported { from: town, .. } => world.get::<SettlementName>(town).map(|n| n.0.clone()),
                    _ => None,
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
                    money,
                    town,
                })
            })
            .collect()
    }
}
