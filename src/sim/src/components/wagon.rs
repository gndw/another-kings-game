use std::collections::VecDeque;

use bevy_ecs::prelude::*;

#[derive(Component, Debug, Clone, Copy)]
pub struct WagonYard(pub Entity);

#[derive(Component, Debug, Clone, Copy)]
pub struct WagonHome(pub Entity);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct WagonNumber(pub u32);

#[derive(Component, Debug, Clone, Copy)]
pub struct WagonCapacity(pub u32);

#[derive(Component, Debug, Clone, Default)]
pub struct WagonCargo(pub Vec<WagonLoad>);

impl WagonCargo {
    pub fn total(&self) -> u32 {
        self.0.iter().map(|l| l.amount).sum()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct WagonLoad {
    pub agreement: Entity,
    pub from: Entity,
    pub to: Entity,
    pub resource: Entity,
    pub amount: u32,
}

#[derive(Component, Debug, Clone, Default)]
pub enum WagonTrip {
    #[default]
    Home,
    Out { to: Entity, day: u32, days: u32, loaded: u32, fetch: Vec<(Entity, u32)> },
    Back { from: Entity, day: u32, days: u32, loaded: u32 },
}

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

#[derive(Debug, Clone, Copy)]
pub struct WagonLeg {
    pub from: Entity,
    pub to: Entity,
    pub loaded: u32,
}
