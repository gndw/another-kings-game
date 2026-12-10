use bevy_ecs::prelude::*;

use super::LandTerrain;

/// Stable id from `terrains.ron` (e.g. `"hills"`); what `lands.ron` refers to.
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct TerrainId(pub String);

#[derive(Component, Debug, Clone)]
pub struct TerrainName(pub String);

/// Map fill colour, as `#rrggbb`. Keep it soft and desaturated.
#[derive(Component, Debug, Clone)]
pub struct TerrainColor(pub String);

/// Back-reference to every land of this terrain.
/// Maintained automatically by bevy from [`LandTerrain`]; never insert it by hand.
#[derive(Component, Debug)]
#[relationship_target(relationship = LandTerrain)]
pub struct TerrainLands(Vec<Entity>);

impl TerrainLands {
    pub fn lands(&self) -> &[Entity] {
        &self.0
    }
}
