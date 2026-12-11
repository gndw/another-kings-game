use bevy_ecs::prelude::*;

use super::MarshReed;

/// Stable id from `map.ron` (e.g. `"fennmoor_marsh"`).
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct MarshId(pub String);

/// Every reed tuft of the marsh, as `[x, y, size]` in map units: its foot and its height.
#[derive(Component, Debug, Clone, Default)]
pub struct MarshReeds(pub Vec<MarshReed>);
