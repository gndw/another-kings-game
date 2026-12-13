//! A convoy: some of a town's carts on one trip to another town and back, with one load of goods. It takes
//! days (`Routes`), and its carts and drivers are gone from their town until it is home again.

use bevy_ecs::prelude::*;
use serde::Deserialize;

use super::Origin;

/// A number of its own, from 1 in the order they were sent (`ConvoysSent`).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConvoyId(pub u32);

/// The carters' yard its carts belong to.
#[derive(Component, Debug, Clone, Copy)]
pub struct ConvoyYard(pub Entity);

/// How many carts it is.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConvoyCarts(pub u32);

/// What it was sent to do.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum ConvoyErrand {
    /// Leaves full, for the other town's storehouses, and comes back empty.
    Deliver,
    /// Leaves empty and comes back with goods, which were set aside for it when it left.
    Fetch,
    /// Like `Deliver`, but to sell what it carries overseas, at the other town's port.
    Export,
}

impl ConvoyErrand {
    /// The settlement the goods go to.
    pub fn goods_to(&self, route: &ConvoyRoute) -> Entity {
        if *self == ConvoyErrand::Fetch { route.home } else { route.to }
    }

    /// The day of the trip on which the goods arrive.
    pub fn unloads_on(&self, route: &ConvoyRoute) -> u32 {
        if *self == ConvoyErrand::Fetch { route.days * 2 } else { route.days }
    }
}

/// The settlements it goes between, by the quickest roads.
#[derive(Component, Debug, Clone, Copy)]
pub struct ConvoyRoute {
    /// Where its carts are from.
    pub home: Entity,
    pub to: Entity,
    /// How many days it takes one way.
    pub days: u32,
}

/// How many days it has been on the road: at `ConvoyRoute::days` it is there, at twice that home again. It
/// stands still while it waits to unload.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ConvoyDay(pub u32);

/// The goods it was sent with or for; 0 once they are unloaded.
#[derive(Component, Debug, Clone, Copy)]
pub struct ConvoyCargo {
    pub resource: Entity,
    pub amount: u32,
    /// Where they are from, as the town that gets them sees it.
    pub origin: Origin,
}
