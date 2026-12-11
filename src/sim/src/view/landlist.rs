//! One row per land, for the Lands screen (`get_lands`). No geometry.

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use super::{KingdomRefView, LandGroundView};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LandRowView {
    pub id: String,
    pub name: String,
    pub settlement_id: Option<String>,
    pub settlement_name: Option<String>,
    /// The kingdom holding this land; `None` when unclaimed.
    pub kingdom: Option<KingdomRefView>,
    /// The grounds it holds, in acres, and what can be built on them.
    pub grounds: Vec<LandGroundView>,
}

impl LandRowView {
    pub fn all(world: &mut World) -> Vec<Self> {
        let mut lands = world.query::<(&LandId, &LandName, &LandGrounds, Option<&LandSettlement>, Option<&LandKingdom>)>();
        let mut rows: Vec<Self> = lands
            .iter(world)
            .map(|(id, name, grounds, settlement, kingdom)| {
                let settlement = settlement.map(|s| s.get());
                LandRowView {
                    id: id.0.clone(),
                    name: name.0.clone(),
                    settlement_id: settlement.and_then(|e| world.get::<SettlementId>(e)).map(|s| s.0.clone()),
                    settlement_name: settlement.and_then(|e| world.get::<SettlementName>(e)).map(|s| s.0.clone()),
                    kingdom: kingdom.and_then(|k| KingdomRefView::of(world, k.0)),
                    grounds: LandGroundView::all(world, grounds, settlement),
                }
            })
            .collect();
        rows.sort_by(|a, b| a.id.cmp(&b.id));
        rows
    }
}
