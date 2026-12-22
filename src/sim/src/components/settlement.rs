use std::collections::{BTreeMap, VecDeque};

use bevy_ecs::prelude::*;

use crate::resources::Give;
use super::{BuildingSettlement, HouseholdMoveReason, KingdomCapital, KingdomSettlements, LandSettlement, HouseholdSettlement, Point};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TradeLink {
    Town(Entity),
    Port(Entity),
}

impl TradeLink {
    pub fn town(&self) -> Entity {
        match *self {
            TradeLink::Town(t) | TradeLink::Port(t) => t,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LocalUse {
    Households,
    Building(Entity),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StockKeep {
    Days(u32),
    Amount(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StockBlock {
    pub keep: StockKeep,
    pub imports: Vec<TradeLink>,
    pub exports: Vec<TradeLink>,
    pub uses: Vec<LocalUse>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StockPlace {
    Block(usize),
    Shared,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StockPlan {
    pub blocks: Vec<StockBlock>,
    pub shared: Vec<TradeLink>,
    pub shared_uses: Vec<LocalUse>,
}

impl StockPlan {
    pub fn use_place(&self, local: LocalUse) -> StockPlace {
        self.blocks
            .iter()
            .position(|b| b.uses.contains(&local))
            .map(StockPlace::Block)
            .or_else(|| self.shared_uses.contains(&local).then_some(StockPlace::Shared))
            .unwrap_or(if self.blocks.is_empty() { StockPlace::Shared } else { StockPlace::Block(0) })
    }

    pub fn open_to(place: StockPlace, sizes: &[u32], held: u32) -> u32 {
        let kept_above: u32 = match place {
            StockPlace::Block(i) => sizes.iter().take(i).sum(),
            StockPlace::Shared => sizes.iter().sum(),
        };
        held.saturating_sub(kept_above)
    }

    pub fn sizes(&self, need: u32, until_harvest: u32) -> Vec<u32> {
        self.blocks
            .iter()
            .map(|b| match b.keep {
                StockKeep::Days(days) => need * (days + until_harvest),
                StockKeep::Amount(amount) => amount,
            })
            .collect()
    }

    pub fn fills(sizes: &[u32], held: u32) -> (Vec<u32>, u32) {
        let mut left = held;
        let fills = sizes
            .iter()
            .map(|&size| {
                let fill = left.min(size);
                left -= fill;
                fill
            })
            .collect();
        (fills, left)
    }

    pub fn imports_from(&self, town: Entity) -> bool {
        self.blocks.iter().any(|b| b.imports.contains(&TradeLink::Town(town)))
    }

    pub fn exports_from(&self, town: Entity) -> Option<StockPlace> {
        let link = TradeLink::Town(town);
        self.blocks
            .iter()
            .position(|b| b.exports.contains(&link))
            .map(StockPlace::Block)
            .or_else(|| self.shared.contains(&link).then_some(StockPlace::Shared))
    }

    pub fn serves_before(&self, first: Entity, then: Entity) -> bool {
        let (Some(place), Some(other)) = (self.exports_from(first), self.exports_from(then)) else { return false };
        let list = self.exports(place);
        let at = |town| list.iter().position(|&l| l == TradeLink::Town(town));
        place == other && at(first) < at(then)
    }

    pub fn exports(&self, place: StockPlace) -> &[TradeLink] {
        match place {
            StockPlace::Block(i) => self.blocks.get(i).map_or(&[], |b| b.exports.as_slice()),
            StockPlace::Shared => &self.shared,
        }
    }

    pub fn untangle(&mut self) {
        let imported: Vec<TradeLink> = self.blocks.iter().flat_map(|b| b.imports.iter().copied()).collect();
        let mut seen: Vec<TradeLink> = Vec::new();
        for list in self.blocks.iter_mut().map(|b| &mut b.exports).chain(std::iter::once(&mut self.shared)) {
            list.retain(|l| {
                let keep = !(matches!(l, TradeLink::Town(_)) && imported.contains(l)) && !seen.contains(l);
                if keep {
                    seen.push(*l);
                }
                keep
            });
        }
        let mut placed: Vec<LocalUse> = Vec::new();
        for list in self.blocks.iter_mut().map(|b| &mut b.uses).chain(std::iter::once(&mut self.shared_uses)) {
            list.retain(|u| {
                let keep = !placed.contains(u);
                placed.push(*u);
                keep
            });
        }
        for block in &mut self.blocks {
            let mut own = Vec::new();
            block.imports.retain(|l| {
                let keep = !own.contains(l);
                own.push(*l);
                keep
            });
        }
    }
}

#[derive(Component, Debug, Clone, Default)]
pub struct SettlementStock(pub BTreeMap<Entity, StockPlan>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TradeShortfall {
    #[default]
    None,
    NoTradingHall,
    Waiting,
    NoPact,
    NoRoute,
    NoSurplus,
    NotShort,
    CantPay,
    NoPort,
    PortFull,
    NoCarts,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct LinkOutcome {
    pub today: u32,
    pub short: TradeShortfall,
}

#[derive(Debug, Clone, Default)]
pub struct BlockOutcome {
    pub size: u32,
    pub fill: u32,
    pub wanted: u32,
    pub ordered: u32,
    pub imports: Vec<LinkOutcome>,
    pub exports: Vec<LinkOutcome>,
}

#[derive(Debug, Clone, Default)]
pub struct StockOutcome {
    pub blocks: Vec<BlockOutcome>,
    pub shared: u32,
    pub shared_exports: Vec<LinkOutcome>,
}

#[derive(Component, Debug, Clone, Default)]
pub struct SettlementStockOutcomes(pub BTreeMap<Entity, StockOutcome>);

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

#[derive(Debug, Clone, Copy)]
pub struct MigrationMove {
    pub town: Entity,
    pub class: Entity,
    pub reason: HouseholdMoveReason,
    pub arrived: bool,
    pub households: u32,
    pub people: u32,
}

#[derive(Component, Debug, Clone, Default)]
pub struct SettlementMigration {
    pub today: Vec<MigrationMove>,
    pub days: VecDeque<Vec<MigrationMove>>,
}

impl SettlementMigration {
    pub fn last(&self, days: usize) -> impl Iterator<Item = &MigrationMove> + Clone {
        self.days.iter().skip(self.days.len().saturating_sub(days)).flatten()
    }
}
