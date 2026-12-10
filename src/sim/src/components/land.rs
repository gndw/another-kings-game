use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

use super::{Polygon, SettlementLocatedIn};

/// Stable, human-readable id from the map files (e.g. `"kingsheart"`).
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct LandId(pub String);

#[derive(Component, Debug, Clone)]
pub struct LandName(pub String);

/// The shape of a land: one or more polygons (islands, exclaves).
#[derive(Component, Debug, Clone)]
pub struct LandTerritory(pub Vec<Polygon>);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LandTerrain {
    Plains,
    Farmlands,
    Hills,
    Mountains,
    Forest,
    Marsh,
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
