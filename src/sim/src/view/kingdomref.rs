//! A short reference to a kingdom (id and name), embedded wherever a holder is shown.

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
    /// The reference for a kingdom entity (e.g. the target of [`LandKingdom`]).
    pub fn of(world: &World, kingdom: Entity) -> Option<Self> {
        let e = world.get_entity(kingdom).ok()?;
        Some(KingdomRefView { id: e.get::<KingdomId>()?.0.clone(), name: e.get::<KingdomName>()?.0.clone() })
    }
}
