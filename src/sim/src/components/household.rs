//! A household: the people who live under one roof. One of them works, for its living; the others are
//! children, the old and those who keep house. Made from `households.ron` when a game starts.

use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use super::{BuildingHouseholds, Coins, SettlementHouseholds, building::take};

/// The settlement it lives in. Bevy mirrors it to [`SettlementHouseholds`].
#[derive(Component, Debug)]
#[relationship(relationship_target = SettlementHouseholds)]
pub struct HouseholdSettlement(pub Entity);

/// Its population class (the entity from `populations.ron`).
#[derive(Component, Debug, Clone, Copy)]
pub struct HouseholdClass(pub Entity);

/// How it lives (a lifestyle entity of its class): what it needs each day and how well its worker works.
/// It is the best one it has or could buy the needs of, chosen each evening (`shopping_households`).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct HouseholdLifestyle(pub Entity);

/// How many people it has, working or not. One of the sizes its lifestyle lists in `LifestyleNeeds`.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct HouseholdSize(pub u32);

/// The building its worker works in, kept from day to day. Only on households that have a job. Bevy
/// mirrors it to [`BuildingHouseholds`].
#[derive(Component, Debug)]
#[relationship(relationship_target = BuildingHouseholds)]
pub struct HouseholdJob(pub Entity);

/// The goods it owns, amount by resource entity. It lives on these, not on the storehouses: each day it
/// uses up its needs (`feeding_households`) and buys what it lacks for the next (`shopping_households`).
#[derive(Component, Debug, Clone, Default)]
pub struct HouseholdInventory(pub BTreeMap<Entity, u32>);

impl HouseholdInventory {
    pub fn get(&self, resource: Entity) -> u32 {
        self.0.get(&resource).copied().unwrap_or(0)
    }

    pub fn put(&mut self, resource: Entity, amount: u32) {
        if amount > 0 {
            *self.0.entry(resource).or_default() += amount;
        }
    }

    /// Take out up to `amount` of `resource`; returns how much came out.
    pub fn take(&mut self, resource: Entity, amount: u32) -> u32 {
        take(&mut self.0, resource, amount)
    }
}

/// The money it has. With a job it is paid its wage each day (`paying_wages`), and spends it at the
/// market.
#[derive(Component, Debug, Clone, PartialEq, Eq, Default)]
pub struct HouseholdCoins(pub Coins);

/// How well it lived today, from 0 (nothing) to 1 (all it needs): the smallest share it had of any of
/// its needs.
#[derive(Component, Debug, Clone, Copy)]
pub struct HouseholdFed(pub f32);

/// How well its worker can work, 1 being a full day's work. Each day it moves a part of the way
/// towards what today allows: its lifestyle's efficiency if it had all it needs, less the less it
/// had (`feeding_households`). It starts at its lifestyle's efficiency.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct HouseholdHealth(pub f32);
