//! A currency from `currencies.ron` (gold, silver…): a kind of coin. What they are worth together, and
//! how to pay with them, is in the `Coinage` resource.

use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

/// Stable id from `currencies.ron` (e.g. `"silver"`).
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct CurrencyId(pub String);

#[derive(Component, Debug, Clone)]
pub struct CurrencyName(pub String);

/// The colour of its icon in the UI, as `#rrggbb`.
#[derive(Component, Debug, Clone)]
pub struct CurrencyColor(pub String);

/// What one coin is worth, in the smallest coin. Every sum of money is a whole number of those.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrencyValue(pub u64);

/// Some coins: how many of each, by currency entity.
pub type Coins = BTreeMap<Entity, u64>;
