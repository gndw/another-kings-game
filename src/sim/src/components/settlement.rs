use std::collections::{BTreeMap, VecDeque};

use bevy_ecs::prelude::*;

use crate::resources::Give;
use super::{BuildingSettlement, KingdomCapital, KingdomSettlements, LandSettlement, HouseholdSettlement, Point, StockRule};

#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SettlementId(pub String);

#[derive(Component, Debug, Clone)]
pub struct SettlementName(pub String);

#[derive(Component, Debug, Clone, Copy)]
pub struct SettlementPosition(pub Point);

#[derive(Component, Debug)]
#[relationship(relationship_target = LandSettlement)]
pub struct SettlementLocatedIn(pub Entity);

#[derive(Component, Debug)]
#[relationship(relationship_target = KingdomSettlements)]
pub struct SettlementKingdom(pub Entity);

#[derive(Component, Debug)]
#[relationship_target(relationship = HouseholdSettlement)]
pub struct SettlementHouseholds(Vec<Entity>);

impl SettlementHouseholds {
    pub fn iter(&self) -> impl Iterator<Item = Entity> + '_ {
        self.0.iter().copied()
    }
}

#[derive(Component, Debug)]
#[relationship_target(relationship = KingdomCapital)]
pub struct SettlementCapitalOf(Entity);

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

#[derive(Component, Debug, Clone, Default)]
pub struct SettlementRules(pub BTreeMap<Entity, Vec<StockRule>>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TradeShortfall {
    #[default]
    None,
    NoTradingHall,
    NoTowns,
    NoSource,
    CantPay,
    NoSurplus,
    NobodyShort,
    NoPact,
    NoPort,
    PortFull,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RuleOutcome {
    pub wanted: u32,
    pub met: u32,
    pub ordered: u32,
    pub incoming: u32,
    pub short: TradeShortfall,
}

#[derive(Component, Debug, Clone, Default)]
pub struct SettlementRuleOutcomes(pub BTreeMap<Entity, Vec<RuleOutcome>>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TradeFlow {
    Sent { to: Entity, give: Give },
    Received { from: Entity, give: Give },
}

#[derive(Debug, Clone, Copy, Default)]
pub struct TradeAmount {
    pub goods: u32,
    pub money: u64,
}

pub type TradeDay = BTreeMap<(Entity, TradeFlow), TradeAmount>;

#[derive(Component, Debug, Clone, Default)]
pub struct SettlementTrades {
    pub today: TradeDay,
    pub days: VecDeque<TradeDay>,
}

impl SettlementTrades {
    pub fn add(&mut self, resource: Entity, flow: TradeFlow, goods: u32, money: u64) {
        let amount = self.today.entry((resource, flow)).or_default();
        amount.goods += goods;
        amount.money += money;
    }

    pub fn last(&self, days: usize) -> impl Iterator<Item = &TradeDay> + Clone {
        self.days.iter().skip(self.days.len().saturating_sub(days))
    }
}
