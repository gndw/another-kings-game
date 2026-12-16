//! An ox-wagon of a Carters' Yard. It carries its town's exports and brings back what is owed to it
//! (`carting_goods`).

use std::collections::VecDeque;

use bevy_ecs::prelude::*;

/// The Carters' Yard it belongs to. Spawned with the yard: its kind's wagons times its count.
#[derive(Component, Debug, Clone, Copy)]
pub struct WagonYard(pub Entity);

/// The settlement it sets out from and comes back to.
#[derive(Component, Debug, Clone, Copy)]
pub struct WagonHome(pub Entity);

/// Its number in its yard, from 1, to tell it apart.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct WagonNumber(pub u32);

/// How much it carries, all goods together.
#[derive(Component, Debug, Clone, Copy)]
pub struct WagonCapacity(pub u32);

/// What it carries now.
#[derive(Component, Debug, Clone, Default)]
pub struct WagonCargo(pub Vec<WagonLoad>);

impl WagonCargo {
    pub fn total(&self) -> u32 {
        self.0.iter().map(|l| l.amount).sum()
    }
}

/// Goods loaded for one agreement.
#[derive(Debug, Clone, Copy)]
pub struct WagonLoad {
    /// The agreement entity; it may have ended since.
    pub agreement: Entity,
    /// The settlements it goes from and to.
    pub from: Entity,
    pub to: Entity,
    /// The resource entity.
    pub resource: Entity,
    pub amount: u32,
}

/// Where it is.
#[derive(Component, Debug, Clone, Default)]
pub enum WagonTrip {
    /// At home, waiting for a load.
    #[default]
    Home,
    /// On its way from home to `to`, on day `day` of `days`, with `loaded` goods aboard, to fetch `fetch`
    /// (agreement entity, amount) there for the way back.
    Out { to: Entity, day: u32, days: u32, loaded: u32, fetch: Vec<(Entity, u32)> },
    /// On its way home from `from`, on day `day` of `days`, with `loaded` goods aboard.
    Back { from: Entity, day: u32, days: u32, loaded: u32 },
}

/// Its last trips, oldest first, up to `WagonLegs::LIMIT`: how full it went from one town to the next.
#[derive(Component, Debug, Clone, Default)]
pub struct WagonLegs(pub VecDeque<WagonLeg>);

impl WagonLegs {
    pub const LIMIT: usize = 10;

    pub fn push(&mut self, leg: WagonLeg) {
        self.0.push_back(leg);
        while self.0.len() > Self::LIMIT {
            self.0.pop_front();
        }
    }
}

/// One trip from a town to the next.
#[derive(Debug, Clone, Copy)]
pub struct WagonLeg {
    pub from: Entity,
    pub to: Entity,
    /// What it carried, out of its capacity.
    pub loaded: u32,
}
