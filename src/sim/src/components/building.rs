//! A building a settlement has built (`settlements.ron` → `buildings`). What it is (ground,
//! production, storage, upgrades) comes from its kind, `BuildingKind*`.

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

/// Its level, from 1 up to its kind's highest level.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildingLevel(pub u32);

/// Whether it worked this month. Set on the first day of each month: a building that got all it
/// consumes is `Active` and produces; one that didn't is `Inactive` and produces nothing. A
/// storehouse holds its goods either way.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BuildingStatus {
    #[default]
    Active,
    Inactive,
}
