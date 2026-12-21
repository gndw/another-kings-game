use std::collections::VecDeque;

use bevy_ecs::prelude::*;

use super::{StockPlan, TradeLink};

pub const REFILL_DAYS: u32 = 30;

pub const TAPER_DAYS: u32 = 7;

pub const REFILL_SPEEDS: [u32; 3] = [150, 200, 300];

pub const HOLD_LEVELS: [u32; 3] = [100, 110, 120];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AgreementKind {
    Town,
    PortSale,
    PortPurchase,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AgreementRoute {
    pub kind: AgreementKind,
    pub from: Entity,
    pub to: Entity,
}

impl AgreementRoute {
    pub fn carted_from(&self, town: Entity) -> bool {
        match self.kind {
            AgreementKind::Town => town == self.from || town == self.to,
            AgreementKind::PortSale => town == self.from,
            AgreementKind::PortPurchase => town == self.to,
        }
    }

    pub fn wanted(town: Entity, plan: &StockPlan, gives_to: impl Fn(Entity) -> bool) -> Vec<AgreementRoute> {
        let mut routes = Vec::new();
        for block in &plan.blocks {
            for &link in &block.imports {
                match link {
                    TradeLink::Town(giver) if gives_to(giver) => {
                        routes.push(AgreementRoute { kind: AgreementKind::Town, from: giver, to: town })
                    }
                    TradeLink::Port(at) if at != town => routes.push(AgreementRoute { kind: AgreementKind::PortPurchase, from: at, to: town }),
                    _ => {}
                }
            }
        }
        let exports = plan.blocks.iter().flat_map(|b| b.exports.iter()).chain(plan.shared.iter());
        for &link in exports {
            if let TradeLink::Port(at) = link
                && at != town
            {
                routes.push(AgreementRoute { kind: AgreementKind::PortSale, from: town, to: at });
            }
        }
        routes.sort();
        routes.dedup();
        routes
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgreementResource(pub Entity);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AgreementCarts {
    pub from: u32,
    pub to: u32,
}

impl AgreementCarts {
    pub fn total(&self) -> u32 {
        self.from + self.to
    }

    pub fn of(&self, route: &AgreementRoute, town: Entity) -> u32 {
        match route.kind {
            AgreementKind::Town if town == route.from => self.from,
            AgreementKind::Town if town == route.to => self.to,
            AgreementKind::PortSale if town == route.from => self.from,
            AgreementKind::PortPurchase if town == route.to => self.to,
            _ => 0,
        }
    }

    pub fn split(route: &AgreementRoute, carts: u32, from_has_yard: bool, to_has_yard: bool) -> Self {
        match (route.kind, from_has_yard, to_has_yard) {
            (AgreementKind::PortSale, true, _) => AgreementCarts { from: carts, to: 0 },
            (AgreementKind::PortPurchase, _, true) => AgreementCarts { from: 0, to: carts },
            (AgreementKind::Town, true, true) => AgreementCarts { from: carts.div_ceil(2), to: carts / 2 },
            (AgreementKind::Town, true, false) => AgreementCarts { from: carts, to: 0 },
            (AgreementKind::Town, false, true) => AgreementCarts { from: 0, to: carts },
            _ => AgreementCarts::default(),
        }
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgreementMode {
    Auto { refill: u32, hold: u32 },
    Fixed(u32),
}

impl Default for AgreementMode {
    fn default() -> Self {
        AgreementMode::Auto { refill: REFILL_SPEEDS[1], hold: HOLD_LEVELS[0] }
    }
}

impl AgreementMode {
    pub fn aim(&self, need: u32, gap: i64) -> u32 {
        match *self {
            AgreementMode::Fixed(daily) => daily,
            AgreementMode::Auto { refill, .. } => {
                let need = need as i64;
                let wanted = need + gap.div_euclid(TAPER_DAYS as i64);
                let top = (need * refill as i64 / 100).max(gap.max(0) / TAPER_DAYS as i64);
                wanted.clamp(0, top) as u32
            }
        }
    }

    pub fn hold(&self) -> u32 {
        match *self {
            AgreementMode::Auto { hold, .. } => hold,
            AgreementMode::Fixed(_) => 100,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AgreementState {
    #[default]
    Idle,
    Refilling { days: u32 },
    Holding,
    Above,
    Covered,
    Selling,
}

impl AgreementState {
    pub fn of(need: u32, gap: i64, aim: u32) -> Self {
        let band = need.max(1) as i64;
        match gap {
            _ if aim == 0 && need == 0 && gap <= 0 => AgreementState::Idle,
            gap if gap > band => AgreementState::Refilling { days: (gap as u64).div_ceil(aim.saturating_sub(need).max(1) as u64).min(u32::MAX as u64) as u32 },
            gap if gap < -band => AgreementState::Above,
            _ => AgreementState::Holding,
        }
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AgreementAim {
    pub wanted: u32,
    pub movable: u32,
    pub need: u32,
    pub state: AgreementState,
}

#[derive(Component, Debug, Clone, Default)]
pub struct AgreementHistory(pub VecDeque<u32>);

impl AgreementHistory {
    pub const AVERAGE_DAYS: usize = 7;

    pub const SHRINK_DAYS: usize = 14;

    pub fn push(&mut self, aim: u32) {
        self.0.push_back(aim);
        while self.0.len() > Self::AVERAGE_DAYS + Self::SHRINK_DAYS {
            self.0.pop_front();
        }
    }

    pub fn peak(&self, today: u32) -> u32 {
        let days: Vec<u32> = self.0.iter().copied().chain(std::iter::once(today)).collect();
        let average = |end: usize| {
            let window = &days[end.saturating_sub(Self::AVERAGE_DAYS)..end];
            window.iter().map(|&n| n as u64).sum::<u64>().div_ceil(window.len().max(1) as u64) as u32
        };
        let first = days.len().saturating_sub(Self::SHRINK_DAYS).max(1);
        (first..=days.len()).map(average).max().unwrap_or(today)
    }
}

pub fn agreement_throughput(carts: f32, capacity: u32, road_days: u32) -> u32 {
    (carts * capacity as f32).floor() as u32 / (2 * road_days.max(1))
}

pub fn carts_for(daily: u32, capacity: u32, road_days: u32) -> u32 {
    (daily as u64 * 2 * road_days.max(1) as u64).div_ceil(capacity.max(1) as u64) as u32
}
