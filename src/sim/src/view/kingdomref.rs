use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KingdomRefView {
    pub id: String,
    pub name: String,
}

impl KingdomRefView {
    pub fn of(world: &World, kingdom: Entity) -> Option<Self> {
        let e = world.get_entity(kingdom).ok()?;
        Some(KingdomRefView { id: e.get::<KingdomId>()?.0.clone(), name: e.get::<KingdomName>()?.0.clone() })
    }
}
