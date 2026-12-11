//! A settlement's building as the UI sees it, embedded in the settlement views.

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use super::BuildingKindRefView;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingView {
    /// What it is: its kind's id and name, what it produces and its highest level.
    pub kind: BuildingKindRefView,
    /// The id of the ground it stands on.
    pub ground_id: String,
    /// From 1 up to `kind.max_level`.
    pub level: u32,
    pub level_name: String,
    /// Acres of its ground it takes at this level.
    pub acres: u32,
    /// What it produces each month at this level.
    pub output: u32,
}

impl BuildingView {
    pub fn of(world: &World, building: Entity) -> Option<Self> {
        let b = world.get_entity(building).ok()?;
        let level = b.get::<BuildingLevel>()?.0;
        let kind_entity = b.get::<BuildingOfKind>()?.0;
        let kind = world.get_entity(kind_entity).ok()?;
        let base = kind.get::<BuildingKindBase>()?;
        let at = kind.get::<BuildingKindLevels>()?.get(level)?;
        Some(BuildingView {
            kind: BuildingKindRefView::of(world, kind_entity)?,
            ground_id: world.get::<GroundId>(kind.get::<BuildingKindGround>()?.0)?.0.clone(),
            level,
            level_name: at.name.clone(),
            acres: base.acres_at(at),
            output: base.output_at(at),
        })
    }

    /// Every building of a settlement, in the order `settlements.ron` lists them.
    pub fn of_settlement(world: &World, settlement: Entity) -> Vec<Self> {
        world
            .get::<SettlementBuildings>(settlement)
            .map(|bs| bs.iter().filter_map(|b| Self::of(world, b)).collect())
            .unwrap_or_default()
    }
}
