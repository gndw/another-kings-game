//! ECS components. Naming rule: every component is prefixed with the entity it belongs to
//! (`Kingdom*`, `Land*`, `Mountain*`, `River*`, `Road*`, `Settlement*`, `Terrain*`), and lives in that entity's file.

mod kingdom;
mod land;
mod mountain;
mod river;
mod road;
mod settlement;
mod terrain;

pub use kingdom::*;
pub use land::*;
pub use mountain::*;
pub use river::*;
pub use road::*;
pub use settlement::*;
pub use terrain::*;

use serde::{Deserialize, Serialize};

/// A 2D point in map units (x right, y down).
pub type Point = [f32; 2];

/// A point on a river: `[x, y, width]` in map units, written `(x, y, width)` in `rivers.ron`.
pub type RiverPoint = [f32; 3];

/// One closed ring of land with optional holes (lakes). Rings are implicitly closed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Polygon {
    pub outer: Vec<Point>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holes: Vec<Vec<Point>>,
}
