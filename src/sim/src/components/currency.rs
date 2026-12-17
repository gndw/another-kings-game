use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct CurrencyId(pub String);

#[derive(Component, Debug, Clone)]
pub struct CurrencyName(pub String);

#[derive(Component, Debug, Clone)]
pub struct CurrencyColor(pub String);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrencyValue(pub u64);

pub type Coins = BTreeMap<Entity, u64>;
