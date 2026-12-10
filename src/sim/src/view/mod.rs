//! Serializable snapshots of the world, sent to the UI.

pub mod kingdomlist;
pub mod kingdomref;
pub mod landlist;
pub mod mapview;
pub mod settlementlist;
pub mod terrainview;

pub use kingdomlist::*;
pub use kingdomref::*;
pub use landlist::*;
pub use mapview::*;
pub use settlementlist::*;
pub use terrainview::*;
