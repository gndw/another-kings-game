use bevy_ecs::prelude::*;

use super::{LandKingdom, SettlementCapitalOf, SettlementKingdom};

/// Stable id from `kingdoms.ron` (e.g. `"varrow"`).
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct KingdomId(pub String);

#[derive(Component, Debug, Clone)]
pub struct KingdomName(pub String);

/// The kingdom's capital settlement. Bevy mirrors it to [`SettlementCapitalOf`] on the settlement.
#[derive(Component, Debug)]
#[relationship(relationship_target = SettlementCapitalOf)]
pub struct KingdomCapital(pub Entity);

/// Every land this kingdom holds.
/// Maintained automatically by bevy from [`LandKingdom`]; never insert it by hand.
#[derive(Component, Debug)]
#[relationship_target(relationship = LandKingdom)]
pub struct KingdomLands(Vec<Entity>);

impl KingdomLands {
    pub fn lands(&self) -> &[Entity] {
        &self.0
    }
}

/// Every settlement this kingdom holds.
/// Maintained automatically by bevy from [`SettlementKingdom`]; never insert it by hand.
#[derive(Component, Debug)]
#[relationship_target(relationship = SettlementKingdom)]
pub struct KingdomSettlements(Vec<Entity>);

impl KingdomSettlements {
    pub fn settlements(&self) -> &[Entity] {
        &self.0
    }
}
