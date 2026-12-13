//! ECS components. Naming rule: every component is prefixed with the entity it belongs to
//! (`Building*`, `BuildingKind*`, `Construction*`, `Convoy*`, `Currency*`, `Field*`, `Forest*`, `Ground*`, `Hill*`, `Household*`, `Kingdom*`, `Land*`, `Lifestyle*`, `Marsh*`, `Mountain*`, `Population*`, `Resource*`, `River*`, `Road*`, `Settlement*`), and lives in that entity's file.

mod building;
mod buildingkind;
mod construction;
mod convoy;
mod currency;
mod field;
mod forest;
mod ground;
mod hill;
mod household;
mod kingdom;
mod land;
mod lifestyle;
mod marsh;
mod mountain;
mod population;
mod resource;
mod river;
mod road;
mod settlement;

pub use building::*;
pub use buildingkind::*;
pub use construction::*;
pub use convoy::*;
pub use currency::*;
pub use field::*;
pub use forest::*;
pub use ground::*;
pub use hill::*;
pub use household::*;
pub use kingdom::*;
pub use land::*;
pub use lifestyle::*;
pub use marsh::*;
pub use mountain::*;
pub use population::*;
pub use resource::*;
pub use river::*;
pub use road::*;
pub use settlement::*;

use serde::{Deserialize, Serialize};

/// A 2D point in map units (x right, y down).
pub type Point = [f32; 2];

/// A point on a river: `[x, y, width]` in map units, written `(x, y, width)` in `map.ron`.
pub type RiverPoint = [f32; 3];

/// A tree of a forest: `[x, y, size]` in map units, written `(x, y, size)` in `map.ron`.
pub type ForestTree = [f32; 3];

/// A reed tuft of a marsh: `[x, y, size]` in map units.
pub type MarshReed = [f32; 3];

/// A field plot: `[x, y, width, height, angle]`, its centre and size in map units and its turn
/// in degrees (clockwise).
pub type FieldPlot = [f32; 5];

/// One closed ring of land with optional holes (lakes). Rings are implicitly closed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Polygon {
    pub outer: Vec<Point>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holes: Vec<Vec<Point>>,
}
