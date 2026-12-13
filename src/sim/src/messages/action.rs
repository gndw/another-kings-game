//! `ActionMessage`: something happened to a building. Systems and observers write one for each
//! thing they do; `recording_actions` reads them all at the end of the tick into the
//! [`ActionLog`](crate::resources::ActionLog).

use bevy_ecs::prelude::*;

use crate::components::ResourceAmount;

/// Something that happened to `building`. Its settlement, land, kingdom and the date are filled
/// in when it is recorded.
#[derive(Message, Debug, Clone)]
pub struct ActionMessage {
    /// The building it happened to (for `Delivered`, the one the goods left).
    pub building: Entity,
    pub action: Action,
}

/// What happened. Goods are never empty and no amount is 0.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// The building ate these from its internal storage (`consuming_resources`).
    Consumed(Vec<ResourceAmount>),
    /// The building made these into its internal storage (`producing_resources`).
    Produced(Vec<ResourceAmount>),
    /// These rotted in the storehouse (`rotting_stockpiles`).
    Rotted(Vec<ResourceAmount>),
    /// The steward paid the kingdom's workers `money` in wages, all together (`paying_wages`). Written on
    /// the steward's office.
    Paid { money: u64 },
    /// The building took on this many extra workers for a while, or let them go again (`staffing_buildings`).
    Hired { workers: u32 },
    LetGo { workers: u32 },
    /// The market sold these to the town's households for `money`, all together (`shopping_households`).
    Retailed { goods: Vec<ResourceAmount>, money: u64 },
    /// The town's carts carried these from the building to `to`: from a storehouse to the market's shelves
    /// (`stocking_markets`) or to a building that consumes them (`feeding_buildings`), or from a producer
    /// to a storehouse (`collecting_production`).
    Delivered { to: Entity, goods: Vec<ResourceAmount> },
    /// The town's carts took these from the storehouse to where more of the building `to` are being built
    /// (`supplying_sites`).
    Supplied { to: Entity, goods: Vec<ResourceAmount> },
    /// This many more of the building were finished (`raising_buildings`).
    Built { count: u32 },
    /// Carts left the building's town with these for the settlement `to`: its own, sent there (`Carters`), or
    /// that town's, come to fetch them (`driving_convoys`). Written on the storage building that keeps the sending town's reserves.
    Shipped { to: Entity, goods: Vec<ResourceAmount> },
    /// Carts brought these into the building's town from the settlement `from` (`driving_convoys`).
    /// Written on the one that keeps the receiving town's.
    Received { from: Entity, goods: Vec<ResourceAmount> },
    /// The kingdom sold these for `money` (in the smallest coin), to the kingdom `to` or, if `None`, overseas. Written on the
    /// steward's office (`trading_kingdoms`, or a port's resale) or the port (`trading_port`).
    Sold { to: Option<Entity>, goods: Vec<ResourceAmount>, money: u64 },
    /// The kingdom bought these for `money`, from the kingdom `from` or, if `None`, overseas. Written
    /// like `Sold`.
    Bought { from: Option<Entity>, goods: Vec<ResourceAmount>, money: u64 },
}

impl ActionMessage {
    /// A message for `goods` (resource, amount) with the zero amounts dropped; `None` if
    /// nothing is left.
    pub fn of(building: Entity, goods: impl IntoIterator<Item = (Entity, u32)>, action: impl FnOnce(Vec<ResourceAmount>) -> Action) -> Option<Self> {
        let goods: Vec<ResourceAmount> =
            goods.into_iter().filter(|&(_, n)| n > 0).map(|(resource, amount)| ResourceAmount { resource, amount }).collect();
        (!goods.is_empty()).then(|| ActionMessage { building, action: action(goods) })
    }
}
