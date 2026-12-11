//! The whole map (lands, settlements, roads and the scenery from `map.ron`), sent to the UI once by `get_map`.

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use super::{BuildingView, KingdomRefView, LandGroundView};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapView {
    pub lands: Vec<LandView>,
    pub settlements: Vec<SettlementView>,
    pub roads: Vec<RoadView>,
    pub rivers: Vec<RiverView>,
    /// Sorted back to front (by the y of their foot), so they can be drawn in order.
    pub mountains: Vec<MountainView>,
    pub forests: Vec<ForestView>,
    /// Sorted back to front, like mountains.
    pub hills: Vec<HillView>,
    pub marshes: Vec<MarshView>,
    pub fields: Vec<FieldView>,
    pub seas: Vec<SeaView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LandView {
    pub id: String,
    pub name: String,
    pub territory: Vec<Polygon>,
    pub settlement_id: Option<String>,
    /// The kingdom holding this land; `None` when unclaimed.
    pub kingdom: Option<KingdomRefView>,
    /// The grounds it holds, in acres, and what can be built on them.
    pub grounds: Vec<LandGroundView>,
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
    pub buildings: Vec<BuildingView>,
}

impl MapView {
    pub fn from_world(world: &mut World) -> Self {
        let mut settlements = world.query::<(
            Entity,
            &SettlementId,
            &SettlementName,
            &SettlementPosition,
            &SettlementLocatedIn,
            Has<SettlementCapitalOf>,
        )>();
        let mut roads = world.query::<(&RoadId, &RoadEnds, &RoadPath)>();
        let mut rivers = world.query::<(&RiverId, &RiverName, &RiverPath)>();
        let mut mountains = world.query::<(&MountainPosition, &MountainSize)>();
        let mut forests = world.query::<(&ForestId, &ForestName, &ForestKind, &ForestTrees)>();
        let mut hills = world.query::<(&HillPosition, &HillSize)>();
        let mut marshes = world.query::<(&MarshId, &MarshReeds)>();
        let mut fields = world.query::<(&FieldId, &FieldPlots)>();
        let mut seas = world.query::<(&SeaId, &SeaDepth, &SeaArea)>();
        let mut lands = world.query::<(
            &LandId,
            &LandName,
            &LandTerritory,
            &LandGrounds,
            Option<&LandSettlement>,
            Option<&LandKingdom>,
        )>();

        let land_id = |e: Entity| world.get::<LandId>(e).map(|id| id.0.clone()).unwrap_or_default();
        let settlement_id =
            |e: Entity| world.get::<SettlementId>(e).map(|id| id.0.clone()).unwrap_or_default();

        let mut view = MapView {
            lands: lands
                .iter(world)
                .map(|(id, name, territory, grounds, settlement, kingdom)| LandView {
                    id: id.0.clone(),
                    name: name.0.clone(),
                    territory: territory.0.clone(),
                    settlement_id: settlement.map(|s| settlement_id(s.get())),
                    kingdom: kingdom.and_then(|k| KingdomRefView::of(world, k.0)),
                    grounds: LandGroundView::all(world, grounds, settlement.map(|s| s.get())),
                })
                .collect(),
            settlements: settlements
                .iter(world)
                .map(|(entity, id, name, pos, located_in, is_capital)| SettlementView {
                    id: id.0.clone(),
                    name: name.0.clone(),
                    land_id: land_id(located_in.0),
                    position: pos.0,
                    is_capital,
                    buildings: BuildingView::of_settlement(world, entity),
                })
                .collect(),
            roads: Vec::new(),
            rivers: Vec::new(),
            mountains: Vec::new(),
            forests: Vec::new(),
            hills: Vec::new(),
            marshes: Vec::new(),
            fields: Vec::new(),
            seas: Vec::new(),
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

        view.forests = forests
            .iter(world)
            .map(|(id, name, kind, trees)| ForestView { id: id.0.clone(), name: name.0.clone(), kind: *kind, trees: trees.0.clone() })
            .collect();
        view.hills = hills
            .iter(world)
            .map(|(pos, size)| HillView { position: pos.0, width: size.width, height: size.height })
            .collect();
        view.marshes = marshes.iter(world).map(|(id, reeds)| MarshView { id: id.0.clone(), reeds: reeds.0.clone() }).collect();
        view.seas = seas
            .iter(world)
            .map(|(id, depth, area)| SeaView { id: id.0.clone(), depth: *depth, area: area.0.clone() })
            .collect();
        view.fields = fields.iter(world).map(|(id, plots)| FieldView { id: id.0.clone(), plots: plots.0.clone() }).collect();

        // Entity iteration order is not meaningful; keep output stable.
        view.lands.sort_by(|a, b| a.id.cmp(&b.id));
        view.settlements.sort_by(|a, b| a.id.cmp(&b.id));
        view.roads.sort_by(|a, b| a.id.cmp(&b.id));
        view.rivers.sort_by(|a, b| a.id.cmp(&b.id));
        view.forests.sort_by(|a, b| a.id.cmp(&b.id));
        view.marshes.sort_by(|a, b| a.id.cmp(&b.id));
        view.fields.sort_by(|a, b| a.id.cmp(&b.id));
        view.seas.sort_by(|a, b| a.id.cmp(&b.id));
        view.hills.sort_by(|a, b| a.position[1].total_cmp(&b.position[1]).then(a.position[0].total_cmp(&b.position[0])));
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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ForestView {
    pub id: String,
    pub name: String,
    pub kind: ForestKind,
    /// `[x, y, size]` per tree: the foot of its trunk and its height, in map units.
    pub trees: Vec<ForestTree>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HillView {
    /// The middle of its foot, in map units; its top is `height` above it.
    pub position: Point,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MarshView {
    pub id: String,
    /// `[x, y, size]` per reed tuft.
    pub reeds: Vec<MarshReed>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldView {
    pub id: String,
    /// `[x, y, width, height, angle]` per plot (centre, size, turn in degrees).
    pub plots: Vec<FieldPlot>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeaView {
    pub id: String,
    pub depth: SeaDepth,
    /// Its outline, in map units.
    pub area: Vec<Point>,
}
