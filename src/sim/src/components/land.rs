use bevy_ecs::prelude::*;

use super::{KingdomLands, Polygon, SettlementLocatedIn, TerrainLands};

/// Stable, human-readable id from the map files (e.g. `"kingsheart"`).
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct LandId(pub String);

#[derive(Component, Debug, Clone)]
pub struct LandName(pub String);

/// The shape of a land: one or more polygons (islands, exclaves).
#[derive(Component, Debug, Clone)]
pub struct LandTerritory(pub Vec<Polygon>);

/// The terrain entity this land is made of. Bevy mirrors it to [`TerrainLands`] on the terrain.
#[derive(Component, Debug)]
#[relationship(relationship_target = TerrainLands)]
pub struct LandTerrain(pub Entity);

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
