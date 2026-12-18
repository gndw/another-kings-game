use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Give {
    Town(Entity),
    Kingdom,
    Partners,
    Export(Entity),
    Overseas(Entity),
    Landed(Entity),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Order {
    pub from: Entity,
    pub to: Entity,
    pub resource: Entity,
    pub give: Give,
}

impl Order {
    pub fn is_carted(&self) -> bool {
        self.from != self.to && !matches!(self.give, Give::Overseas(_))
    }
}

#[derive(Resource, Debug, Clone, Default)]
pub struct Orders(pub BTreeMap<Order, u32>);
