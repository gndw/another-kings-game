//! `ActionMessage`: something happened to a building. Systems and observers write one for each
//! thing they do; `recording_actions` reads them all at the end of the tick into the
//! [`ActionLog`](crate::resources::ActionLog).

use bevy_ecs::prelude::*;

use crate::components::ResourceAmount;

/// Something that happened to `building`. Its settlement, land, kingdom and the date are filled
/// in when it is recorded.
#[derive(Message, Debug, Clone)]
pub struct ActionMessage {
    /// The building it happened to.
    pub building: Entity,
    pub action: Action,
}

/// What happened. Goods are never empty and no amount is 0.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// The building used up these from the storehouses (`consuming_resources`).
    Consumed(Vec<ResourceAmount>),
    /// The building made these, and brought them into the storehouses (`producing_resources`).
    Produced(Vec<ResourceAmount>),
    /// These rotted in the storehouse, or were lost because they didn't fit in it (`rotting_stockpiles`).
    Rotted(Vec<ResourceAmount>),
    /// The building paid its workers `money` in wages, all together, from its kingdom's treasury (`paying_wages`).
    Paid { money: u64 },
    /// The market sold these to the town's households for `money`, all together (`shopping_households`).
    Retailed { goods: Vec<ResourceAmount>, money: u64 },
    /// Wagons took these out of the storehouse, sent to the settlement `to` (`carting_goods`).
    Exported { goods: Vec<ResourceAmount>, to: Entity },
    /// Wagons brought these into the storehouse from the settlement `from`, and its kingdom was paid `money` for them
    /// (0 within a kingdom, or if it couldn't be paid) (`carting_goods`).
    Imported { goods: Vec<ResourceAmount>, from: Entity, money: u64 },
    /// The port sold these to merchants from overseas for `money`, all together, paid to the treasuries of the
    /// kingdoms that exported them (`shipping_exports`).
    Shipped { goods: Vec<ResourceAmount>, money: u64 },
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
