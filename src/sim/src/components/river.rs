use bevy_ecs::prelude::*;

use super::RiverPoint;

/// Stable id from `rivers.ron` (e.g. `"brightwater"`).
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct RiverId(pub String);

#[derive(Component, Debug, Clone)]
pub struct RiverName(pub String);

/// The river's course from source to mouth, as `[x, y, width]` in map units. The UI draws a
/// smooth curve through it whose width changes from point to point.
#[derive(Component, Debug, Clone, Default)]
pub struct RiverPath(pub Vec<RiverPoint>);
