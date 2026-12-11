//! Short references to resources, embedded wherever one is shown.

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;

/// A short reference to a resource.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceRefView {
    pub id: String,
    pub name: String,
}

/// An amount of a resource: produced, consumed, held or owed.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceAmountView {
    pub id: String,
    pub name: String,
    pub amount: u32,
}

impl ResourceRefView {
    pub fn of(world: &World, resource: Entity) -> Option<Self> {
        let e = world.get_entity(resource).ok()?;
        Some(ResourceRefView { id: e.get::<ResourceId>()?.0.clone(), name: e.get::<ResourceName>()?.0.clone() })
    }
}

impl ResourceAmountView {
    pub fn of(world: &World, resource: Entity, amount: u32) -> Option<Self> {
        let r = ResourceRefView::of(world, resource)?;
        Some(ResourceAmountView { id: r.id, name: r.name, amount })
    }

    /// The views of `amounts`, each scaled by `multiplier`.
    pub fn scaled(world: &World, amounts: &[ResourceAmount], multiplier: f32) -> Vec<Self> {
        amounts.iter().filter_map(|a| Self::of(world, a.resource, scale(a.amount, multiplier))).collect()
    }
}
