use bevy_ecs::prelude::*;

use super::BuildingKindGround;

/// Stable id from `grounds.ron` (e.g. `"open_land"`); what `map.ron` and `buildings.ron` refer to.
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct GroundId(pub String);

#[derive(Component, Debug, Clone)]
pub struct GroundName(pub String);

/// Back-reference to every building kind that stands on this ground.
/// Maintained automatically by bevy from [`BuildingKindGround`]; never insert it by hand.
#[derive(Component, Debug)]
#[relationship_target(relationship = BuildingKindGround)]
pub struct GroundBuildingKinds(Vec<Entity>);

impl GroundBuildingKinds {
    pub fn iter(&self) -> impl Iterator<Item = Entity> + '_ {
        self.0.iter().copied()
    }
}
