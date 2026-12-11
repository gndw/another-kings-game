use bevy_ecs::prelude::*;

use super::Point;

/// A road is a trade route between two settlements, by land or by sea.
///
/// Stable id, `"<from>~<to>"` from the settlement ids in `map.ron` → `roads` (e.g. `"brightvale~kingsport"`).
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct RoadId(pub String);

/// The two settlement entities a road joins. Roads are two-way; the order is only the file's.
#[derive(Component, Debug, Clone, Copy)]
pub struct RoadEnds(pub [Entity; 2]);

/// The road's line in map units: the first settlement, the hand-drawn path from `map.ron` → `roads`,
/// then the second settlement. The UI draws a smooth curve through it.
#[derive(Component, Debug, Clone, Default)]
pub struct RoadPath(pub Vec<Point>);
