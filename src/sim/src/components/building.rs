use std::collections::{BTreeMap, VecDeque};

use bevy_ecs::prelude::*;

use super::{BuildingKindBuildings, Coins, HouseholdJob, SettlementBuildings};

#[derive(Component, Debug)]
#[relationship(relationship_target = SettlementBuildings)]
pub struct BuildingSettlement(pub Entity);

#[derive(Component, Debug)]
#[relationship(relationship_target = BuildingKindBuildings)]
pub struct BuildingOfKind(pub Entity);

#[derive(Component, Debug)]
#[relationship(relationship_target = BuildingSubBuildings)]
pub struct BuildingManagedBy(pub Entity);

#[derive(Component, Debug)]
#[relationship_target(relationship = BuildingManagedBy)]
pub struct BuildingSubBuildings(Vec<Entity>);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildingCount(pub u32);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildingEnabled(pub bool);

#[derive(Component, Debug)]
#[relationship_target(relationship = HouseholdJob)]
pub struct BuildingHouseholds(Vec<Entity>);

impl BuildingHouseholds {
    pub fn iter(&self) -> impl Iterator<Item = Entity> + '_ {
        self.0.iter().copied()
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct BuildingStaff {
    pub assigned: u32,
    pub needed: u32,
    pub groups_share: f32,
}

impl BuildingStaff {
    pub fn share(&self) -> f32 {
        if self.needed == 0 { 1.0 } else { self.groups_share }
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct BuildingEfficiency(pub f32);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BuildingLogistics {
    pub capacity: u32,
    pub used: u32,
}

impl BuildingLogistics {
    pub fn left(&self) -> u32 {
        self.capacity.saturating_sub(self.used)
    }
}

#[derive(Component, Debug, Clone, Default)]
pub struct BuildingPortHold(pub BTreeMap<(Entity, Entity), u32>);

impl BuildingPortHold {
    pub const DAYS: u32 = 7;

    pub fn total(&self) -> u32 {
        self.0.values().sum()
    }

    pub fn room(&self, a_day: u32) -> u32 {
        a_day.saturating_mul(Self::DAYS).saturating_sub(self.total())
    }
}

#[derive(Component, Debug, Clone, Default)]
pub struct BuildingPortLanded(pub BTreeMap<(Entity, Entity), u32>);

impl BuildingPortLanded {
    pub fn get(&self, buyer: Entity, resource: Entity) -> u32 {
        self.0.get(&(buyer, resource)).copied().unwrap_or(0)
    }

    pub fn take(&mut self, buyer: Entity, resource: Entity, amount: u32) -> u32 {
        let Some(have) = self.0.get_mut(&(buyer, resource)) else { return 0 };
        let took = amount.min(*have);
        *have -= took;
        if *have == 0 {
            self.0.remove(&(buyer, resource));
        }
        took
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct BuildingSupplied(pub f32);

#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub enum BuildingCrop {
    #[default]
    Resting,
    Growing { worked: f32 },
    Harvesting { grown: f32, days: u32 },
}

#[derive(Component, Debug, Clone, PartialEq)]
pub struct BuildingCycle {
    pub day: u32,
    pub work: VecDeque<f32>,
}

impl BuildingCycle {
    pub fn running(per_days: u32) -> Self {
        BuildingCycle { day: 0, work: vec![1.0; per_days as usize].into() }
    }

    pub fn advance(&mut self, work: f32) {
        self.day = self.day % self.work.len() as u32 + 1;
        self.work.pop_front();
        self.work.push_back(work);
    }

    pub fn pace(&self) -> f32 {
        self.work.iter().sum::<f32>() / self.work.len() as f32
    }

    pub fn due(&self, count: u32, ahead: u32) -> u32 {
        let per_days = self.work.len() as u32;
        let day = (self.day + ahead + per_days - 1) % per_days;
        (day + 1) * count / per_days - day * count / per_days
    }

    pub fn share(&self, ahead: u32, work: f32) -> f32 {
        let done: f32 = self.work.iter().skip(ahead as usize).sum();
        (done + ahead as f32 * work) / self.work.len() as f32
    }
}

#[derive(Component, Debug, Clone, Default)]
pub struct BuildingStockpile(pub BTreeMap<Entity, u32>);

impl BuildingStockpile {
    pub fn total(&self) -> u32 {
        self.0.values().sum()
    }

    pub fn get(&self, resource: Entity) -> u32 {
        self.0.get(&resource).copied().unwrap_or(0)
    }

    pub fn put(&mut self, resource: Entity, amount: u32, capacity: u32) -> u32 {
        let put = amount.min(capacity.saturating_sub(self.total()));
        if put > 0 {
            *self.0.entry(resource).or_default() += put;
        }
        put
    }

    pub fn take(&mut self, resource: Entity, amount: u32) -> u32 {
        take(&mut self.0, resource, amount)
    }
}

#[derive(Component, Debug, Clone, Default)]
pub struct BuildingRot(pub BTreeMap<Entity, f32>);

#[derive(Component, Debug, Clone, Default)]
pub struct BuildingDemands(pub BTreeMap<Entity, u32>);

#[derive(Component, Debug, Clone, Default)]
pub struct BuildingNeeds {
    pub households: BTreeMap<Entity, u32>,
    pub buildings: BTreeMap<Entity, u32>,
}

impl BuildingNeeds {
    pub fn total(&self) -> BTreeMap<Entity, u32> {
        let mut total = self.households.clone();
        for (&r, &n) in &self.buildings {
            *total.entry(r).or_default() += n;
        }
        total
    }
}

#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKeeper;

#[derive(Component, Debug, Clone, Default)]
pub struct BuildingReserves(pub BTreeMap<Entity, u32>);

#[derive(Component, Debug, Clone, Default)]
pub struct BuildingProvisions(pub BTreeMap<Entity, u32>);

#[derive(Component, Debug, Clone, PartialEq, Eq, Default)]
pub struct BuildingTreasury(pub Coins);

#[derive(Component, Debug, Clone, Default)]
pub struct BuildingHistory {
    pub days: VecDeque<BuildingDay>,
    pub held: BTreeMap<Entity, u32>,
}

impl BuildingHistory {
    pub fn push(&mut self, day: BuildingDay, limit: usize) {
        self.days.push_back(day);
        while self.days.len() > limit {
            self.days.pop_front();
        }
    }

    pub fn last(&self, days: usize) -> impl Iterator<Item = &BuildingDay> + Clone {
        self.days.iter().skip(self.days.len().saturating_sub(days))
    }
}

#[derive(Debug, Clone, Default)]
pub struct BuildingDay {
    pub produced: BTreeMap<Entity, u32>,
    pub consumed: BTreeMap<Entity, u32>,
    pub rotted: BTreeMap<Entity, u32>,
    pub sold: BTreeMap<Entity, u32>,
    pub exported: BTreeMap<Entity, u32>,
    pub imported: BTreeMap<Entity, u32>,
    pub earned: u64,
    pub moved: BuildingLogistics,
    pub efficiency: Option<f32>,
    pub stock_change: BTreeMap<Entity, i64>,
}

pub(super) fn take(goods: &mut BTreeMap<Entity, u32>, resource: Entity, amount: u32) -> u32 {
    let Some(have) = goods.get_mut(&resource) else { return 0 };
    let took = amount.min(*have);
    *have -= took;
    if *have == 0 {
        goods.remove(&resource);
    }
    took
}
