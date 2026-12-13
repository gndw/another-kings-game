//! A resource, what buildings produce and consume. Never name a type plain `Resource`: that is
//! bevy's trait.

use bevy_ecs::prelude::*;

/// Stable id from `resources.ron` (e.g. `"iron_ore"`); what `buildings.ron` refers to.
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResourceId(pub String);

#[derive(Component, Debug, Clone)]
pub struct ResourceName(pub String);

/// Its place in `resources.ron`, from 0: the order the UI lists resources in.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ResourceOrder(pub usize);

/// What it is worth, in gold per 1,000: what kingdoms pay each other for it. Ports trade at a share
/// of it (`BuildingKindPort`).
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct ResourcePrice(pub f64);

/// An amount of one resource: what a building produces, consumes or costs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceAmount {
    /// The resource entity.
    pub resource: Entity,
    pub amount: u32,
}
