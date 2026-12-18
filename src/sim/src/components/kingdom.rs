use std::collections::{BTreeMap, BTreeSet};

use bevy_ecs::prelude::*;

use super::{LandKingdom, SettlementCapitalOf, SettlementKingdom};

#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct KingdomId(pub String);

#[derive(Component, Debug, Clone)]
pub struct KingdomName(pub String);

#[derive(Component, Debug)]
#[relationship(relationship_target = SettlementCapitalOf)]
pub struct KingdomCapital(pub Entity);

#[derive(Component, Debug)]
#[relationship_target(relationship = LandKingdom)]
pub struct KingdomLands(Vec<Entity>);

impl KingdomLands {
    pub fn lands(&self) -> &[Entity] {
        &self.0
    }
}

#[derive(Component, Debug)]
#[relationship_target(relationship = SettlementKingdom)]
pub struct KingdomSettlements(Vec<Entity>);

impl KingdomSettlements {
    pub fn settlements(&self) -> &[Entity] {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StockRule {
    Reserve { days: u32, import: bool },
    SupplyTown(Entity),
    SupplyKingdom,
    SellToPartners,
    Export,
}

impl StockRule {
    pub fn imports(rules: &[StockRule]) -> bool {
        rules.iter().any(|r| matches!(r, StockRule::Reserve { import: true, .. }))
    }

    pub fn reserve_days(rules: &[StockRule]) -> Option<u32> {
        rules.iter().filter_map(|r| if let StockRule::Reserve { days, .. } = r { Some(*days) } else { None }).max()
    }
}

#[derive(Component, Debug, Clone, Default)]
pub struct KingdomRules(pub BTreeMap<Entity, Vec<StockRule>>);

#[derive(Component, Debug, Clone, Default)]
pub struct KingdomPacts(pub BTreeSet<Entity>);
