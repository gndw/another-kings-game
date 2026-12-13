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
    /// The town administration paid the town's workers `money` in wages, all together (`paying_wages`).
    /// Written on the administration.
    Paid { money: u64 },
    /// The market sold these to the town's households for `money`, all together (`shopping_households`).
    Retailed { goods: Vec<ResourceAmount>, money: u64 },
    /// The town administration carried these from the building to `to`: from a storehouse to a
    /// building's internal storage for its needs (`feeding_buildings`), or from a producer to a
    /// storehouse (`administering_production`).
    Delivered { to: Entity, goods: Vec<ResourceAmount> },
    /// The kingdom's steward shipped these from the building's town to the settlement `to`
    /// (`stewarding_trade`), or to another kingdom's capital or a port, once sold. Written on the sending town's administration.
    Shipped { to: Entity, goods: Vec<ResourceAmount> },
    /// The kingdom's steward brought these into the building's town from the settlement `from`.
    /// Written on the receiving town's administration.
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
