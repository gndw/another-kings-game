use bevy_ecs::prelude::*;
use super::{BuildingSettlement, KingdomCapital, KingdomSettlements, LandSettlement, Point, PopulationGroup};

#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SettlementId(pub String);

#[derive(Component, Debug, Clone)]
pub struct SettlementName(pub String);

/// Where the settlement is drawn on the map.
#[derive(Component, Debug, Clone, Copy)]
pub struct SettlementPosition(pub Point);

/// The land this settlement sits in.
#[derive(Component, Debug)]
#[relationship(relationship_target = LandSettlement)]
pub struct SettlementLocatedIn(pub Entity);

/// The kingdom holding this settlement, if any. Bevy mirrors it to [`KingdomSettlements`].
/// At spawn it is the kingdom of the settlement's land.
#[derive(Component, Debug)]
#[relationship(relationship_target = KingdomSettlements)]
pub struct SettlementKingdom(pub Entity);

/// The people who live here, by population class (in `settlements.ron` order). Everyone eats
/// each day; a share of them work the settlement's buildings.
#[derive(Component, Debug, Clone, Default)]
pub struct SettlementPopulation(pub Vec<PopulationGroup>);

impl SettlementPopulation {
    pub fn total(&self) -> u32 {
        self.0.iter().map(|g| g.count).sum()
    }
}

/// How well its people ate today, from 0 (nothing) to 1 (all they need): the smallest share they
/// got of any of their needs. Hungry people work less: it scales the settlement's workforce.
#[derive(Component, Debug, Clone, Copy)]
pub struct SettlementFed(pub f32);

/// Present when this settlement is a kingdom's capital: back-reference to that kingdom.
/// Maintained automatically by bevy from [`KingdomCapital`]; never insert it by hand.
#[derive(Component, Debug)]
#[relationship_target(relationship = KingdomCapital)]
pub struct SettlementCapitalOf(Entity);

/// Back-reference to every building this settlement owns, in the order `settlements.ron` lists them.
/// Maintained automatically by bevy from [`BuildingSettlement`]; never insert it by hand.
#[derive(Component, Debug)]
#[relationship_target(relationship = BuildingSettlement)]
pub struct SettlementBuildings(Vec<Entity>);

impl SettlementBuildings {
    pub fn iter(&self) -> impl Iterator<Item = Entity> + '_ {
        self.0.iter().copied()
    }
}

impl SettlementCapitalOf {
    pub fn get(&self) -> Entity {
        self.0
    }
}
