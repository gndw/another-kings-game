//! Serializable snapshots of the world, sent to the UI.

pub mod actionlogview;
pub mod balanceview;
pub mod buildingstatsview;
pub mod buildingview;
pub mod clockview;
pub mod groundview;
pub mod kingdomlist;
pub mod kingdomref;
pub mod landlist;
pub mod mapview;
pub mod moneyview;
pub mod resourceview;
pub mod settlementlist;
pub mod stockpileview;
pub mod supplyview;
pub mod tradeview;

pub use actionlogview::*;
pub use balanceview::*;
pub use buildingstatsview::*;
pub use buildingview::*;
pub use clockview::*;
pub use groundview::*;
pub use kingdomlist::*;
pub use kingdomref::*;
pub use landlist::*;
pub use mapview::*;
pub use moneyview::*;
pub use resourceview::*;
pub use settlementlist::*;
pub use stockpileview::*;
pub use supplyview::*;
pub use tradeview::*;
