//! A trade agreement the player made: one town sends another an amount of one good each day. Wagons carry it
//! (`carting_goods`); the agreement keeps count of what is owed and what came in.

use std::collections::VecDeque;

use bevy_ecs::prelude::*;

/// Stable id, `"<from>><to>:<resource>"` (e.g. `"emberfell>brightvale:wood"`): a pair of towns has at most one
/// agreement for each good.
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct AgreementId(pub String);

/// The settlement that sends the goods.
#[derive(Component, Debug, Clone, Copy)]
pub struct AgreementFrom(pub Entity);

/// The settlement that gets them.
#[derive(Component, Debug, Clone, Copy)]
pub struct AgreementTo(pub Entity);

/// The resource entity sent.
#[derive(Component, Debug, Clone, Copy)]
pub struct AgreementGood(pub Entity);

/// Marks an export: the goods are sent to the port building it holds, whose town is `AgreementTo`, and sold there
/// to merchants from overseas (`shipping_exports`) instead of stored. Its id is `"<from>><port town>.port:<resource>"`.
#[derive(Component, Debug, Clone, Copy)]
pub struct AgreementExport(pub Entity);

/// Marks a one-time shipment: it sends `amount` once (its `AgreementRate` too), all owed from the start, and ends
/// itself when all of it came (`completing_shipments`). Its id ends in `":once<n>"`.
#[derive(Component, Debug, Clone, Copy)]
pub struct AgreementOnce {
    pub amount: u32,
    /// How much of it came so far, into the receiving town or the port's hold.
    pub delivered: u32,
}

/// How much of it is sent a day, on average: wagons carry it in loads.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgreementRate(pub u32);

/// What is owed and no wagon has taken on yet: it grows by the rate each day, up to `AgreementOwed::cap`, and
/// shrinks as wagons load it or set out to fetch it.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct AgreementOwed(pub u32);

impl AgreementOwed {
    /// The most that is owed at once: two round trips of it, so a town that falls behind isn't sent a flood
    /// when it catches up.
    pub fn cap(rate: u32, days_away: u32) -> u32 {
        rate.saturating_mul(2 * (2 * days_away + 1))
    }
}

/// What came in on each of the last days, oldest first, up to `AgreementDeliveries::LIMIT` days; starts empty,
/// with the agreement.
#[derive(Component, Debug, Clone, Default)]
pub struct AgreementDeliveries(pub VecDeque<u32>);

impl AgreementDeliveries {
    /// How many days it keeps: enough to even out loads that come in every few days.
    pub const LIMIT: usize = 30;

    pub fn push(&mut self, delivered: u32) {
        self.0.push_back(delivered);
        while self.0.len() > Self::LIMIT {
            self.0.pop_front();
        }
    }

    /// What came in a day, on average over the days it keeps.
    pub fn a_day(&self) -> f32 {
        if self.0.is_empty() { 0.0 } else { self.0.iter().sum::<u32>() as f32 / self.0.len() as f32 }
    }
}

/// Why less comes in than agreed, as of today (`carting_goods`).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AgreementShortfall {
    /// Nothing holds it back.
    #[default]
    None,
    /// The sending town has too little above the reserve it keeps for itself.
    SourceShort,
    /// The goods are there, but no wagon is free to carry them.
    NoWagons,
    /// No road leads from one town to the other.
    NoRoad,
    /// The goods came, but the receiving kingdom couldn't pay for the last load; it was given unpaid.
    Unpaid,
    /// An export whose port holds as much as it can ship in `BuildingPortHold::DAYS` days: no more is sent for now.
    PortFull,
}
