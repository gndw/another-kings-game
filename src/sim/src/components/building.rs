//! A building a settlement has built on a ground of its land (`settlements.ron` → `buildings`).
//! What it is (ground, output, levels) comes from its kind, `BuildingKind*`.

use bevy_ecs::prelude::*;

use super::{BuildingKindBuildings, SettlementBuildings};

/// The settlement that owns this building. Bevy mirrors it to [`SettlementBuildings`].
#[derive(Component, Debug)]
#[relationship(relationship_target = SettlementBuildings)]
pub struct BuildingSettlement(pub Entity);

/// What kind of building this is. Bevy mirrors it to [`BuildingKindBuildings`].
#[derive(Component, Debug)]
#[relationship(relationship_target = BuildingKindBuildings)]
pub struct BuildingOfKind(pub Entity);

/// Its level, from 1 up to the number of levels its kind has.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildingLevel(pub u32);
