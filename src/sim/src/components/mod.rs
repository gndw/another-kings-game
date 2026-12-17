mod agreement;
mod building;
mod buildingkind;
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
mod wagon;

pub use agreement::*;
pub use building::*;
pub use buildingkind::*;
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
pub use wagon::*;

use serde::{Deserialize, Serialize};

pub type Point = [f32; 2];

pub type RiverPoint = [f32; 3];

pub type ForestTree = [f32; 3];

pub type MarshReed = [f32; 3];

pub type FieldPlot = [f32; 5];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Polygon {
    pub outer: Vec<Point>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holes: Vec<Vec<Point>>,
}
