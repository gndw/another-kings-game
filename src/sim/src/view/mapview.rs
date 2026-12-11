//! The whole map (lands, settlements, roads, rivers and mountains), sent to the UI once by `get_map`.

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use super::{KingdomRefView, TerrainView};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapView {
    pub lands: Vec<LandView>,
    pub settlements: Vec<SettlementView>,
    pub roads: Vec<RoadView>,
    pub rivers: Vec<RiverView>,
    /// Sorted back to front (by the y of their foot), so they can be drawn in order.
    pub mountains: Vec<MountainView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LandView {
    pub id: String,
    pub name: String,
    pub terrain: TerrainView,
    pub territory: Vec<Polygon>,
    pub settlement_id: Option<String>,
    /// The kingdom holding this land; `None` when unclaimed.
    pub kingdom: Option<KingdomRefView>,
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
        let mut roads = world.query::<(&RoadId, &RoadEnds, &RoadPath)>();
        let mut rivers = world.query::<(&RiverId, &RiverName, &RiverPath)>();
        let mut mountains = world.query::<(&MountainPosition, &MountainSize)>();
        let mut lands = world.query::<(
            &LandId,
            &LandName,
            &LandTerrain,
            &LandTerritory,
            Option<&LandSettlement>,
            Option<&LandKingdom>,
        )>();

        let land_id = |e: Entity| world.get::<LandId>(e).map(|id| id.0.clone()).unwrap_or_default();
        let settlement_id =
            |e: Entity| world.get::<SettlementId>(e).map(|id| id.0.clone()).unwrap_or_default();

        let mut view = MapView {
            lands: lands
                .iter(world)
                .filter_map(|(id, name, terrain, territory, settlement, kingdom)| Some(LandView {
                    id: id.0.clone(),
                    name: name.0.clone(),
                    terrain: TerrainView::of(world, terrain.0)?,
                    territory: territory.0.clone(),
                    settlement_id: settlement.map(|s| settlement_id(s.get())),
                    kingdom: kingdom.and_then(|k| KingdomRefView::of(world, k.0)),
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
            roads: Vec::new(),
            rivers: Vec::new(),
            mountains: Vec::new(),
        };

        view.roads = roads
            .iter(world)
            .map(|(id, ends, path)| RoadView {
                id: id.0.clone(),
                settlement_ids: [settlement_id(ends.0[0]), settlement_id(ends.0[1])],
                points: path.0.clone(),
            })
            .collect();

        view.rivers = rivers
            .iter(world)
            .map(|(id, name, path)| RiverView { id: id.0.clone(), name: name.0.clone(), points: path.0.clone() })
            .collect();

        view.mountains = mountains
            .iter(world)
            .map(|(pos, size)| MountainView { position: pos.0, width: size.width, height: size.height })
            .collect();

        // Entity iteration order is not meaningful; keep output stable.
        view.lands.sort_by(|a, b| a.id.cmp(&b.id));
        view.settlements.sort_by(|a, b| a.id.cmp(&b.id));
        view.roads.sort_by(|a, b| a.id.cmp(&b.id));
        view.rivers.sort_by(|a, b| a.id.cmp(&b.id));
        view.mountains.sort_by(|a, b| a.position[1].total_cmp(&b.position[1]).then(a.position[0].total_cmp(&b.position[0])));
        view
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoadView {
    pub id: String,
    /// The two settlements it joins.
    pub settlement_ids: [String; 2],
    /// The line to draw: the first settlement, the hand-drawn path, then the second settlement.
    pub points: Vec<Point>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RiverView {
    pub id: String,
    pub name: String,
    /// Source to mouth, as `[x, y, width]` in map units.
    pub points: Vec<RiverPoint>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MountainView {
    /// The middle of its foot, in map units; the peak is `height` above it.
    pub position: Point,
    pub width: f32,
    pub height: f32,
}
