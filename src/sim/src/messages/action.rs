use bevy_ecs::prelude::*;

use crate::components::{HouseholdMoveReason, ResourceAmount};

#[derive(Message, Debug, Clone)]
pub struct ActionMessage {
    pub building: Entity,
    pub action: Action,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Consumed(Vec<ResourceAmount>),
    Produced(Vec<ResourceAmount>),
    Rotted(Vec<ResourceAmount>),
    Paid { money: u64 },
    Retailed { goods: Vec<ResourceAmount>, money: u64 },
    Exported { goods: Vec<ResourceAmount>, to: Entity },
    Imported { goods: Vec<ResourceAmount>, from: Entity, money: u64 },
    Shipped { goods: Vec<ResourceAmount>, money: u64 },
    Left { to: Entity, moved: Moved },
    Arrived { from: Entity, moved: Moved },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moved {
    pub class: Entity,
    pub reason: HouseholdMoveReason,
    pub households: u32,
    pub people: u32,
}

impl ActionMessage {
    pub fn of(building: Entity, goods: impl IntoIterator<Item = (Entity, u32)>, action: impl FnOnce(Vec<ResourceAmount>) -> Action) -> Option<Self> {
        let goods: Vec<ResourceAmount> =
            goods.into_iter().filter(|&(_, n)| n > 0).map(|(resource, amount)| ResourceAmount { resource, amount }).collect();
        (!goods.is_empty()).then(|| ActionMessage { building, action: action(goods) })
    }
}
