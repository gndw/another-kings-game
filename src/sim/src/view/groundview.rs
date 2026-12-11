//! A land's grounds as the UI sees them, with what can be built on each. Embedded in the land
//! views (`LandView`, `LandRowView`).

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use super::BuildingView;

/// One ground of a land: how many acres it holds and how many are built on, and the kinds of
/// building that stand on it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LandGroundView {
    pub id: String,
    pub name: String,
    pub acres: u32,
    /// Acres taken by the buildings of the land's settlement; the rest is free.
    pub used_acres: u32,
    /// In `buildings.ron` order.
    pub buildings: Vec<BuildingKindRefView>,
}

/// A short reference to a kind of building, with what it produces and its highest level.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingKindRefView {
    pub id: String,
    pub name: String,
    pub produces: ResourceRefView,
    pub max_level: usize,
}

/// A short reference to a resource.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceRefView {
    pub id: String,
    pub name: String,
}

impl LandGroundView {
    /// The views of a land's grounds, in the order the land lists them, with the acres its
    /// settlement (if any) has built on.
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
        let used_acres = buildings.iter().filter(|b| b.ground_id == id).map(|b| b.acres).sum();
        Some(LandGroundView {
            id,
            name: ground.get::<GroundName>()?.0.clone(),
            acres: land_ground.acres,
            used_acres,
            buildings: kinds,
        })
    }
}

impl BuildingKindRefView {
    pub fn of(world: &World, kind: Entity) -> Option<Self> {
        let e = world.get_entity(kind).ok()?;
        Some(BuildingKindRefView {
            id: e.get::<BuildingKindId>()?.0.clone(),
            name: e.get::<BuildingKindName>()?.0.clone(),
            produces: ResourceRefView::of(world, e.get::<BuildingKindProduces>()?.0)?,
            max_level: e.get::<BuildingKindLevels>()?.0.len(),
        })
    }
}

impl ResourceRefView {
    pub fn of(world: &World, resource: Entity) -> Option<Self> {
        let e = world.get_entity(resource).ok()?;
        Some(ResourceRefView { id: e.get::<ResourceId>()?.0.clone(), name: e.get::<ResourceName>()?.0.clone() })
    }
}
