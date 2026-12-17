use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use super::{BuildingKindRefView, BuildingView};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LandGroundView {
    pub id: String,
    pub name: String,
    pub acres: u32,
    pub used_acres: u32,
    pub buildings: Vec<BuildingKindRefView>,
}

impl LandGroundView {
    pub fn all(world: &World, grounds: &LandGrounds, settlement: Option<Entity>) -> Vec<Self> {
        let buildings = settlement.map(|s| BuildingView::of_settlement(world, s)).unwrap_or_default();
        grounds.0.iter().filter_map(|g| Self::of(world, *g, &buildings)).collect()
    }

    fn of(world: &World, land_ground: LandGround, buildings: &[BuildingView]) -> Option<Self> {
        let ground = world.get_entity(land_ground.ground).ok()?;
        let kinds: Vec<_> = ground
            .get::<GroundBuildingKinds>()
            .map(|kinds| kinds.iter().filter_map(|k| BuildingKindRefView::of(world, k)).collect())
            .unwrap_or_default();
        let id = ground.get::<GroundId>()?.0.clone();
        let used_acres = buildings
            .iter()
            .filter(|b| b.ground_id.as_deref() == Some(id.as_str()))
            .filter_map(|b| b.acres)
            .sum();
        Some(LandGroundView {
            id,
            name: ground.get::<GroundName>()?.0.clone(),
            acres: land_ground.acres,
            used_acres,
            buildings: kinds,
        })
    }
}
