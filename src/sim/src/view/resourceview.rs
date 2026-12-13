//! Short references to resources, embedded wherever one is shown.

use std::collections::BTreeMap;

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

    /// The views of `amounts` (by resource entity), in `resources.ron` order.
    pub fn listed(world: &World, amounts: &BTreeMap<Entity, u32>) -> Vec<Self> {
        let mut list: Vec<_> = amounts.iter().collect();
        list.sort_by_key(|(r, _)| world.get::<ResourceOrder>(**r).copied());
        list.into_iter().filter_map(|(&r, &n)| Self::of(world, r, n)).collect()
    }
}
