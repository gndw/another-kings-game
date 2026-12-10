//! A terrain as the UI sees it, embedded wherever a land's terrain is shown.

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TerrainView {
    pub id: String,
    pub name: String,
    pub color: String,
}

impl TerrainView {
    /// The view of a terrain entity (e.g. the target of a land's [`LandTerrain`]).
    pub fn of(world: &World, terrain: Entity) -> Option<Self> {
        let e = world.get_entity(terrain).ok()?;
        Some(TerrainView {
            id: e.get::<TerrainId>()?.0.clone(),
            name: e.get::<TerrainName>()?.0.clone(),
            color: e.get::<TerrainColor>()?.0.clone(),
        })
    }
}
