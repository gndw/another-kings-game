use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use crate::messages::{Action, Moved};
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
    pub kingdom: Option<KingdomRefView>,
    pub settlement_id: String,
    pub building: String,
    pub kind: ActionKindView,
    pub goods: Vec<ResourceAmountView>,
    pub money: Option<Vec<CoinsView>>,
    pub town: Option<String>,
    pub moved: Option<MovedHouseholdsView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MovedHouseholdsView {
    pub class: String,
    pub reason: MoveReasonView,
    pub households: u32,
    pub people: u32,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum MoveReasonView {
    Work,
    Unhappy,
}

impl MoveReasonView {
    pub fn of(reason: HouseholdMoveReason) -> Self {
        match reason {
            HouseholdMoveReason::Work => Self::Work,
            HouseholdMoveReason::Unhappy => Self::Unhappy,
        }
    }
}

impl MovedHouseholdsView {
    fn of(world: &World, moved: &Moved) -> Option<Self> {
        Some(MovedHouseholdsView {
            class: world.get::<PopulationName>(moved.class)?.0.clone(),
            reason: MoveReasonView::of(moved.reason),
            households: moved.households,
            people: moved.people,
        })
    }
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
    Left,
    Arrived,
}

impl ActionLogEntryView {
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
                    Action::Left { .. } => (ActionKindView::Left, &nothing),
                    Action::Arrived { .. } => (ActionKindView::Arrived, &nothing),
                };
                let money = match e.action {
                    Action::Paid { money } | Action::Retailed { money, .. } | Action::Shipped { money, .. } => Some(CoinsView::of_sum(world, money)),
                    Action::Imported { money, .. } if money > 0 => Some(CoinsView::of_sum(world, money)),
                    _ => None,
                };
                let town = match e.action {
                    Action::Exported { to: town, .. }
                    | Action::Imported { from: town, .. }
                    | Action::Left { to: town, .. }
                    | Action::Arrived { from: town, .. } => world.get::<SettlementName>(town).map(|n| n.0.clone()),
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
                    building: building_name(e.building).unwrap_or_else(|| "Households".to_string()),
                    kind,
                    goods: goods.iter().filter_map(|a| ResourceAmountView::of(world, a.resource, a.amount)).collect(),
                    money,
                    town,
                    moved: match &e.action {
                        Action::Left { moved, .. } | Action::Arrived { moved, .. } => MovedHouseholdsView::of(world, moved),
                        _ => None,
                    },
                })
            })
            .collect()
    }
}
