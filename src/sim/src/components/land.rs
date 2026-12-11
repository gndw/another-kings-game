use bevy_ecs::prelude::*;

use super::{KingdomLands, Polygon, SettlementLocatedIn};

/// Stable, human-readable id from the map files (e.g. `"kingsheart"`).
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct LandId(pub String);

#[derive(Component, Debug, Clone)]
pub struct LandName(pub String);

/// The shape of a land: one or more polygons (islands, exclaves).
#[derive(Component, Debug, Clone)]
pub struct LandTerritory(pub Vec<Polygon>);

/// The grounds this land holds and how many acres of each, in `grounds.ron` order. Grounds it
/// has none of are left out.
#[derive(Component, Debug, Clone, Default)]
pub struct LandGrounds(pub Vec<LandGround>);

#[derive(Debug, Clone, Copy)]
pub struct LandGround {
    /// The ground entity.
    pub ground: Entity,
    pub acres: u32,
}

/// Back-reference to the (at most one) settlement in this land.
/// Maintained automatically by bevy from [`SettlementLocatedIn`]; never insert it by hand.
#[derive(Component, Debug)]
#[relationship_target(relationship = SettlementLocatedIn)]
pub struct LandSettlement(Entity);

impl LandSettlement {
    pub fn get(&self) -> Entity {
        self.0
    }
}

/// The kingdom holding this land, if any. Bevy mirrors it to [`KingdomLands`] on the kingdom.
#[derive(Component, Debug)]
#[relationship(relationship_target = KingdomLands)]
pub struct LandKingdom(pub Entity);
