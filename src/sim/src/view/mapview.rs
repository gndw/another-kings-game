//! The whole map (lands and settlements), sent to the UI once by `get_map`.

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapView {
    pub lands: Vec<LandView>,
    pub settlements: Vec<SettlementView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LandView {
    pub id: String,
    pub name: String,
    pub terrain: LandTerrain,
    pub territory: Vec<Polygon>,
    pub settlement_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettlementView {
    pub id: String,
    pub name: String,
    pub kind: SettlementKind,
    pub land_id: String,
    pub position: Point,
}

impl MapView {
    pub fn from_world(world: &mut World) -> Self {
        let mut settlements = world.query::<(
            &SettlementId,
            &SettlementName,
            &SettlementKind,
            &SettlementPosition,
            &SettlementLocatedIn,
        )>();
        let mut lands = world.query::<(
            &LandId,
            &LandName,
            &LandTerrain,
            &LandTerritory,
            Option<&LandSettlement>,
        )>();

        let land_id = |e: Entity| world.get::<LandId>(e).map(|id| id.0.clone()).unwrap_or_default();
        let settlement_id =
            |e: Entity| world.get::<SettlementId>(e).map(|id| id.0.clone()).unwrap_or_default();

        let mut view = MapView {
            lands: lands
                .iter(world)
                .map(|(id, name, terrain, territory, settlement)| LandView {
                    id: id.0.clone(),
                    name: name.0.clone(),
                    terrain: *terrain,
                    territory: territory.0.clone(),
                    settlement_id: settlement.map(|s| settlement_id(s.get())),
                })
                .collect(),
            settlements: settlements
                .iter(world)
                .map(|(id, name, kind, pos, located_in)| SettlementView {
                    id: id.0.clone(),
                    name: name.0.clone(),
                    kind: *kind,
                    land_id: land_id(located_in.0),
                    position: pos.0,
                })
                .collect(),
        };
        // Entity iteration order is not meaningful; keep output stable.
        view.lands.sort_by(|a, b| a.id.cmp(&b.id));
        view.settlements.sort_by(|a, b| a.id.cmp(&b.id));
        view
    }
}
