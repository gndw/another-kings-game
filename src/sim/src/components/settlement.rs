use bevy_ecs::prelude::*;
use super::{KingdomCapital, KingdomSettlements, LandSettlement, Point};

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

impl SettlementCapitalOf {
    pub fn get(&self) -> Entity {
        self.0
    }
}
