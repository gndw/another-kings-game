//! A settlement's stockpile as the UI sees it, embedded in the settlement views.

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use super::{BuildingView, ResourceAmountView};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockpileView {
    /// What its storage buildings hold together.
    pub capacity: u32,
    /// What it holds now, all resources together.
    pub used: u32,
    /// What it holds, resource by resource, in `resources.ron` order; only what it has some of.
    pub goods: Vec<ResourceAmountView>,
}

impl StockpileView {
    /// The stockpile of `settlement`, whose buildings are `buildings`.
    pub fn of(world: &World, settlement: Entity, buildings: &[BuildingView]) -> Self {
        let stockpile = world.get::<SettlementStockpile>(settlement);
        let mut held: Vec<_> = stockpile.map(|s| s.0.iter().filter(|(_, n)| **n > 0).collect()).unwrap_or_default();
        held.sort_by_key(|(r, _)| world.get::<ResourceOrder>(**r).copied());
        StockpileView {
            capacity: buildings.iter().filter_map(|b| b.capacity).sum(),
            used: stockpile.map_or(0, |s| s.total()),
            goods: held.into_iter().filter_map(|(&r, &n)| ResourceAmountView::of(world, r, n)).collect(),
        }
    }
}
