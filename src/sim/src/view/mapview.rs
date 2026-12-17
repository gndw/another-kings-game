use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use super::{KingdomRefView, LandGroundView};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapView {
    pub lands: Vec<LandView>,
    pub settlements: Vec<SettlementView>,
    pub roads: Vec<RoadView>,
    pub rivers: Vec<RiverView>,
    pub mountains: Vec<MountainView>,
    pub forests: Vec<ForestView>,
    pub hills: Vec<HillView>,
    pub marshes: Vec<MarshView>,
    pub fields: Vec<FieldView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LandView {
    pub id: String,
    pub name: String,
    pub territory: Vec<Polygon>,
    pub settlement_id: Option<String>,
    pub kingdom: Option<KingdomRefView>,
    pub grounds: Vec<LandGroundView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettlementView {
    pub id: String,
    pub name: String,
    pub land_id: String,
    pub position: Point,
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
        let mut forests = world.query::<(&ForestId, &ForestName, &ForestKind, &ForestTrees)>();
        let mut hills = world.query::<(&HillPosition, &HillSize)>();
        let mut marshes = world.query::<(&MarshId, &MarshReeds)>();
        let mut fields = world.query::<(&FieldId, &FieldPlots)>();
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
            forests: Vec::new(),
            hills: Vec::new(),
            marshes: Vec::new(),
            fields: Vec::new(),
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
        view.fields = fields.iter(world).map(|(id, plots)| FieldView { id: id.0.clone(), plots: plots.0.clone() }).collect();

        view.lands.sort_by(|a, b| a.id.cmp(&b.id));
        view.settlements.sort_by(|a, b| a.id.cmp(&b.id));
        view.roads.sort_by(|a, b| a.id.cmp(&b.id));
        view.rivers.sort_by(|a, b| a.id.cmp(&b.id));
        view.forests.sort_by(|a, b| a.id.cmp(&b.id));
        view.marshes.sort_by(|a, b| a.id.cmp(&b.id));
        view.fields.sort_by(|a, b| a.id.cmp(&b.id));
        view.hills.sort_by(|a, b| a.position[1].total_cmp(&b.position[1]).then(a.position[0].total_cmp(&b.position[0])));
        view.mountains.sort_by(|a, b| a.position[1].total_cmp(&b.position[1]).then(a.position[0].total_cmp(&b.position[0])));
        view
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoadView {
    pub id: String,
    pub settlement_ids: [String; 2],
    pub points: Vec<Point>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RiverView {
    pub id: String,
    pub name: String,
    pub points: Vec<RiverPoint>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MountainView {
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
    pub trees: Vec<ForestTree>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HillView {
    pub position: Point,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MarshView {
    pub id: String,
    pub reeds: Vec<MarshReed>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldView {
    pub id: String,
    pub plots: Vec<FieldPlot>,
}
