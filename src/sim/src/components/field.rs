use bevy_ecs::prelude::*;

use super::FieldPlot;

/// Stable id from `map.ron` (e.g. `"brightvale_fields"`).
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct FieldId(pub String);

/// Every plot, as `[x, y, width, height, angle]`: its centre and size in map units, and its
/// turn in degrees (clockwise).
#[derive(Component, Debug, Clone, Default)]
pub struct FieldPlots(pub Vec<FieldPlot>);
