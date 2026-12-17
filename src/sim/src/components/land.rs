use bevy_ecs::prelude::*;

use super::{KingdomLands, Polygon, SettlementLocatedIn};

#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct LandId(pub String);

#[derive(Component, Debug, Clone)]
pub struct LandName(pub String);

#[derive(Component, Debug, Clone)]
pub struct LandTerritory(pub Vec<Polygon>);

#[derive(Component, Debug, Clone, Default)]
pub struct LandGrounds(pub Vec<LandGround>);

#[derive(Debug, Clone, Copy)]
pub struct LandGround {
    pub ground: Entity,
    pub acres: u32,
}

#[derive(Component, Debug)]
#[relationship_target(relationship = SettlementLocatedIn)]
pub struct LandSettlement(Entity);

impl LandSettlement {
    pub fn get(&self) -> Entity {
        self.0
    }
}

#[derive(Component, Debug)]
#[relationship(relationship_target = KingdomLands)]
pub struct LandKingdom(pub Entity);
