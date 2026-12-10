use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

use super::{LandSettlement, Point};

#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SettlementId(pub String);

#[derive(Component, Debug, Clone)]
pub struct SettlementName(pub String);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SettlementKind {
    Castle,
    City,
    Temple,
}

/// Where the settlement is drawn on the map.
#[derive(Component, Debug, Clone, Copy)]
pub struct SettlementPosition(pub Point);

/// The land this settlement sits in.
#[derive(Component, Debug)]
#[relationship(relationship_target = LandSettlement)]
pub struct SettlementLocatedIn(pub Entity);
