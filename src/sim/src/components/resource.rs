//! A resource, what buildings produce. Never name a type plain `Resource`: that is bevy's trait.

use bevy_ecs::prelude::*;

use super::BuildingKindProduces;

/// Stable id from `resources.ron` (e.g. `"iron_ore"`); what `buildings.ron` refers to.
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResourceId(pub String);

#[derive(Component, Debug, Clone)]
pub struct ResourceName(pub String);

/// Back-reference to every building kind that produces this resource.
/// Maintained automatically by bevy from [`BuildingKindProduces`]; never insert it by hand.
#[derive(Component, Debug)]
#[relationship_target(relationship = BuildingKindProduces)]
pub struct ResourceBuildingKinds(Vec<Entity>);
