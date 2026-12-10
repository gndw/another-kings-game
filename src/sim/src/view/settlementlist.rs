//! One row per settlement, for the Settlements screen (`get_settlements`).

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use super::TerrainView;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettlementRowView {
    pub id: String,
    pub name: String,
    pub land_id: String,
    pub land_name: String,
    pub land_terrain: TerrainView,
}

impl SettlementRowView {
    pub fn all(world: &mut World) -> Vec<Self> {
        let mut settlements = world.query::<(&SettlementId, &SettlementName, &SettlementLocatedIn)>();
        let mut rows: Vec<Self> = settlements
            .iter(world)
            .filter_map(|(id, name, located_in)| {
                let land = world.entity(located_in.0);
                Some(SettlementRowView {
                    id: id.0.clone(),
                    name: name.0.clone(),
                    land_id: land.get::<LandId>()?.0.clone(),
                    land_name: land.get::<LandName>()?.0.clone(),
                    land_terrain: TerrainView::of(world, land.get::<LandTerrain>()?.0)?,
                })
            })
            .collect();
        rows.sort_by(|a, b| a.id.cmp(&b.id));
        rows
    }
}
