//! One row per land, for the Lands screen (`get_lands`). No geometry.

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use super::{KingdomRefView, TerrainView};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LandRowView {
    pub id: String,
    pub name: String,
    pub terrain: TerrainView,
    pub settlement_id: Option<String>,
    pub settlement_name: Option<String>,
    /// The kingdom holding this land; `None` when unclaimed.
    pub kingdom: Option<KingdomRefView>,
}

impl LandRowView {
    pub fn all(world: &mut World) -> Vec<Self> {
        let mut lands = world.query::<(&LandId, &LandName, &LandTerrain, Option<&LandSettlement>, Option<&LandKingdom>)>();
        let mut rows: Vec<Self> = lands
            .iter(world)
            .filter_map(|(id, name, terrain, settlement, kingdom)| {
                let settlement = settlement.map(|s| s.get());
                Some(LandRowView {
                    id: id.0.clone(),
                    name: name.0.clone(),
                    terrain: TerrainView::of(world, terrain.0)?,
                    settlement_id: settlement.and_then(|e| world.get::<SettlementId>(e)).map(|s| s.0.clone()),
                    settlement_name: settlement.and_then(|e| world.get::<SettlementName>(e)).map(|s| s.0.clone()),
                    kingdom: kingdom.and_then(|k| KingdomRefView::of(world, k.0)),
                })
            })
            .collect();
        rows.sort_by(|a, b| a.id.cmp(&b.id));
        rows
    }
}
