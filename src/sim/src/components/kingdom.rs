use std::collections::BTreeSet;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StockRule {
    Reserve { days: u32, import_from: Vec<Entity>, buy_from: Vec<Entity>, buy_at: Vec<Entity> },
    SupplyTown(Vec<Entity>),
    SellToTown(Vec<Entity>),
    Export(Vec<Entity>),
}

impl StockRule {
    pub fn gives_to(&self) -> &[Entity] {
        match self {
            StockRule::Reserve { .. } => &[],
            StockRule::SupplyTown(towns) | StockRule::SellToTown(towns) | StockRule::Export(towns) => towns,
        }
    }

    pub fn untangle(rules: &mut [StockRule]) {
        let (mut imported, mut bought) = (Vec::new(), Vec::new());
        for rule in rules.iter() {
            if let StockRule::Reserve { import_from, buy_from, .. } = rule {
                imported.extend(import_from.iter().copied());
                bought.extend(buy_from.iter().copied());
            }
        }
        for rule in rules.iter_mut() {
            match rule {
                StockRule::SupplyTown(towns) => towns.retain(|t| !imported.contains(t)),
                StockRule::SellToTown(towns) => towns.retain(|t| !bought.contains(t)),
                _ => {}
            }
        }
    }

    pub fn reserve_days(rules: &[StockRule]) -> Option<u32> {
        rules.iter().filter_map(|r| if let StockRule::Reserve { days, .. } = r { Some(*days) } else { None }).max()
    }
}

#[derive(Component, Debug, Clone, Default)]
pub struct KingdomPacts(pub BTreeSet<Entity>);
