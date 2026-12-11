use bevy_ecs::prelude::*;
use super::{BuildingSettlement, KingdomCapital, KingdomSettlements, LandSettlement, Point};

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

/// The goods a settlement holds, amount by resource entity. It can hold at most the capacity of
/// its storage buildings, all resources together. Starts from `settlements.ron` → `stockpile`.
#[derive(Component, Debug, Clone, Default)]
pub struct SettlementStockpile(pub std::collections::BTreeMap<Entity, u32>);

impl SettlementStockpile {
    /// Everything it holds, all resources together.
    pub fn total(&self) -> u32 {
        self.0.values().sum()
    }
}

impl SettlementCapitalOf {
    pub fn get(&self) -> Entity {
        self.0
    }
}
