//! Money as the UI sees it: coins, the most valuable first.

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use crate::resources::Coinage;

/// Some coins of one currency.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoinsView {
    /// The currency's id and name.
    pub id: String,
    pub name: String,
    /// The colour of its icon, as `#rrggbb`.
    pub color: String,
    pub amount: u64,
}

impl CoinsView {
    /// These coins; only the currencies there are some of.
    pub fn of(world: &World, coins: &Coins) -> Vec<Self> {
        world
            .resource::<Coinage>()
            .currencies
            .iter()
            .filter_map(|(currency, _)| {
                let amount = coins.get(currency).copied().filter(|&n| n > 0)?;
                let c = world.get_entity(*currency).ok()?;
                Some(CoinsView {
                    id: c.get::<CurrencyId>()?.0.clone(),
                    name: c.get::<CurrencyName>()?.0.clone(),
                    color: c.get::<CurrencyColor>()?.0.clone(),
                    amount,
                })
            })
            .collect()
    }

    /// A sum of money, in as few coins as possible.
    pub fn of_sum(world: &World, sum: u64) -> Vec<Self> {
        Self::of(world, &world.resource::<Coinage>().coins(sum))
    }
}

/// A sum of money counted in the most valuable currency alone, so a fraction of its coin.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoneyView {
    /// The currency's id and name.
    pub id: String,
    pub name: String,
    /// The colour of its icon, as `#rrggbb`.
    pub color: String,
    pub amount: f64,
}

impl MoneyView {
    /// `sum`, in the smallest coin, counted in the most valuable currency.
    pub fn of_sum(world: &World, sum: f64) -> Option<Self> {
        let &(currency, value) = world.resource::<Coinage>().currencies.first()?;
        let c = world.get_entity(currency).ok()?;
        Some(MoneyView {
            id: c.get::<CurrencyId>()?.0.clone(),
            name: c.get::<CurrencyName>()?.0.clone(),
            color: c.get::<CurrencyColor>()?.0.clone(),
            amount: sum / value as f64,
        })
    }
}
