use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

use crate::resources::YearDay;

use super::{BuildingOfKind, GroundBuildingKinds, ResourceAmount};

#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct BuildingKindId(pub String);

#[derive(Component, Debug, Clone)]
pub struct BuildingKindName(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuildingType {
    Treasury,
    Market,
    Trade,
    Transport,
    Port,
    Storage,
    Management,
    Production,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildingKindType(pub BuildingType);

#[derive(Component, Debug)]
#[relationship(relationship_target = GroundBuildingKinds)]
pub struct BuildingKindGround(pub Entity);

#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindAcres(pub u32);

#[derive(Component, Debug, Clone)]
pub struct BuildingKindProduces(pub Vec<ResourceAmount>);

#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindPerDays(pub u32);

#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindSeason {
    pub sow: YearDay,
    pub harvest: YearDay,
    pub harvest_days: u32,
}

#[derive(Component, Debug, Clone)]
pub struct BuildingKindConsumes(pub Vec<ResourceAmount>);

#[derive(Component, Debug, Clone)]
pub struct BuildingKindWorkers(pub Vec<WorkerGroup>);

impl BuildingKindWorkers {
    pub fn wage(&self, population: Entity) -> u64 {
        self.0.iter().find(|g| g.population == population).map_or(0, |g| g.wage)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkerGroup {
    pub wage: u64,
    pub population: Entity,
    pub count: u32,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindLogistics(pub u32);

#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindOverflowLoss(pub f32);

#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindMarketplace;

#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindTradingHall;

#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindPort {
    pub buys_at: f32,
    pub sells_at: f32,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindWagons {
    pub count: u32,
    pub capacity: u32,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingKindCapacity(pub u32);

#[derive(Component, Debug, Clone)]
pub struct BuildingKindDescription(pub String);

pub fn daily_needs(consumes: Option<&BuildingKindConsumes>, count: u32) -> Vec<(Entity, u32)> {
    consumes.map(|c| c.0.iter().map(|a| (a.resource, a.amount * count)).collect()).unwrap_or_default()
}

pub fn workers_needed(workers: Option<&BuildingKindWorkers>, count: u32) -> Vec<(Entity, u32)> {
    workers.map(|w| w.0.iter().map(|g| (g.population, g.count * count)).collect()).unwrap_or_default()
}

pub fn scale(amount: u32, share: f32) -> u32 {
    (amount as f32 * share).round() as u32
}

#[derive(Component, Debug)]
#[relationship_target(relationship = BuildingOfKind)]
pub struct BuildingKindBuildings(Vec<Entity>);
