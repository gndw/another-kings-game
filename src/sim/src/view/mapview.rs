//! The whole map (lands and settlements), sent to the UI once by `get_map`.

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use super::TerrainView;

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
    pub terrain: TerrainView,
    pub territory: Vec<Polygon>,
    pub settlement_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettlementView {
    pub id: String,
    pub name: String,
    pub land_id: String,
    pub position: Point,
    /// Capitals get the full marker on the map; other settlements a small dot.
    pub is_capital: bool,
}

impl MapView {
    pub fn from_world(world: &mut World) -> Self {
        let mut settlements = world.query::<(
            &SettlementId,
            &SettlementName,
            &SettlementPosition,
            &SettlementLocatedIn,
            Has<SettlementCapitalOf>,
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
                .filter_map(|(id, name, terrain, territory, settlement)| Some(LandView {
                    id: id.0.clone(),
                    name: name.0.clone(),
                    terrain: TerrainView::of(world, terrain.0)?,
                    territory: territory.0.clone(),
                    settlement_id: settlement.map(|s| settlement_id(s.get())),
                }))
                .collect(),
            settlements: settlements
                .iter(world)
                .map(|(id, name, pos, located_in, is_capital)| SettlementView {
                    id: id.0.clone(),
                    name: name.0.clone(),
                    land_id: land_id(located_in.0),
                    position: pos.0,
                    is_capital,
                })
                .collect(),
        };
        // Entity iteration order is not meaningful; keep output stable.
        view.lands.sort_by(|a, b| a.id.cmp(&b.id));
        view.settlements.sort_by(|a, b| a.id.cmp(&b.id));
        view
    }
}
