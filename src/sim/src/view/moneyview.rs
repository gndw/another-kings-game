use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use crate::resources::Coinage;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoinsView {
    pub id: String,
    pub name: String,
    pub color: String,
    pub amount: u64,
}

impl CoinsView {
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

    pub fn of_sum(world: &World, sum: u64) -> Vec<Self> {
        Self::of(world, &world.resource::<Coinage>().coins(sum))
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoneyView {
    pub id: String,
    pub name: String,
    pub color: String,
    pub amount: f64,
}

impl MoneyView {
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
