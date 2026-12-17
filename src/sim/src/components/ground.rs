use bevy_ecs::prelude::*;

use super::BuildingKindGround;

#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct GroundId(pub String);

#[derive(Component, Debug, Clone)]
pub struct GroundName(pub String);

#[derive(Component, Debug)]
#[relationship_target(relationship = BuildingKindGround)]
pub struct GroundBuildingKinds(Vec<Entity>);

impl GroundBuildingKinds {
    pub fn iter(&self) -> impl Iterator<Item = Entity> + '_ {
        self.0.iter().copied()
    }
}
