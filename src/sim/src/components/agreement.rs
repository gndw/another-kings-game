use std::collections::VecDeque;

use bevy_ecs::prelude::*;

#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct AgreementId(pub String);

#[derive(Component, Debug, Clone, Copy)]
pub struct AgreementFrom(pub Entity);

#[derive(Component, Debug, Clone, Copy)]
pub struct AgreementTo(pub Entity);

#[derive(Component, Debug, Clone, Copy)]
pub struct AgreementGood(pub Entity);

#[derive(Component, Debug, Clone, Copy)]
pub struct AgreementExport(pub Entity);

#[derive(Component, Debug, Clone, Copy)]
pub struct AgreementOnce {
    pub amount: u32,
    pub delivered: u32,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgreementRate(pub u32);

#[derive(Component, Debug, Clone, Copy, Default)]
pub struct AgreementOwed(pub u32);

impl AgreementOwed {
    pub fn cap(rate: u32, days_away: u32) -> u32 {
        rate.saturating_mul(2 * (2 * days_away + 1))
    }
}

#[derive(Component, Debug, Clone, Default)]
pub struct AgreementDeliveries(pub VecDeque<u32>);

impl AgreementDeliveries {
    pub const LIMIT: usize = 30;

    pub fn push(&mut self, delivered: u32) {
        self.0.push_back(delivered);
        while self.0.len() > Self::LIMIT {
            self.0.pop_front();
        }
    }

    pub fn a_day(&self) -> f32 {
        if self.0.is_empty() { 0.0 } else { self.0.iter().sum::<u32>() as f32 / self.0.len() as f32 }
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AgreementShortfall {
    #[default]
    None,
    SourceShort,
    NoWagons,
    NoRoad,
    Unpaid,
    PortFull,
}
