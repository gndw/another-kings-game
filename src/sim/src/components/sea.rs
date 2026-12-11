use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

use super::Point;

/// Stable id from `map.ron` (e.g. `"kingsport_strait"`).
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SeaId(pub String);

/// How deep the water of a sea area is; the map shades it lighter or darker.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all(serialize = "camelCase"))]
pub enum SeaDepth {
    /// Banks and straits, near the coast.
    Shallow,
    /// The open ocean.
    Deep,
}

/// The outline of a sea area, in map units (closed implicitly).
#[derive(Component, Debug, Clone, Default)]
pub struct SeaArea(pub Vec<Point>);
