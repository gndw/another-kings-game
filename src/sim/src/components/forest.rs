use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

use super::ForestTree;

/// Stable id from `map.ron` (e.g. `"ashwood"`).
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ForestId(pub String);

#[derive(Component, Debug, Clone)]
pub struct ForestName(pub String);

/// What its trees look like on the map.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all(serialize = "camelCase"))]
pub enum ForestKind {
    /// Round crowns.
    #[default]
    Broadleaf,
    /// Pointed, for high and cold ground.
    Pine,
}

/// Every tree of the forest, as `[x, y, size]` in map units: the foot of its trunk and its height.
#[derive(Component, Debug, Clone, Default)]
pub struct ForestTrees(pub Vec<ForestTree>);
