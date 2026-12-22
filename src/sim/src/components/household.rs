use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use super::{BuildingHouseholds, Coins, SettlementHouseholds, building::take};

#[derive(Component, Debug)]
#[relationship(relationship_target = SettlementHouseholds)]
pub struct HouseholdSettlement(pub Entity);

#[derive(Component, Debug, Clone, Copy)]
pub struct HouseholdClass(pub Entity);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct HouseholdLifestyle(pub Entity);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct HouseholdSize(pub u32);

#[derive(Component, Debug)]
#[relationship(relationship_target = BuildingHouseholds)]
pub struct HouseholdJob(pub Entity);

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

    pub fn take(&mut self, resource: Entity, amount: u32) -> u32 {
        take(&mut self.0, resource, amount)
    }
}

#[derive(Component, Debug, Clone, PartialEq, Eq, Default)]
pub struct HouseholdCoins(pub Coins);

#[derive(Component, Debug, Clone, Copy)]
pub struct HouseholdFed(pub f32);

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct HouseholdHappiness(pub f32);

#[derive(Component, Debug, Clone, Copy, Default)]
pub struct HouseholdJobless(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HouseholdMoveReason {
    Work,
    Unhappy,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct HouseholdMoving {
    pub from: Entity,
    pub to: Entity,
    pub days_left: u32,
    pub reason: HouseholdMoveReason,
}
