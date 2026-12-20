use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;

use crate::components::*;

#[derive(SystemParam)]
pub struct StockAccess<'w, 's> {
    towns: Query<'w, 's, (&'static SettlementStock, &'static SettlementStockOutcomes)>,
}

impl StockAccess<'_, '_> {
    pub fn open(&self, settlement: Entity, resource: Entity, local: LocalUse, held: u32) -> u32 {
        let Ok((stock, outcomes)) = self.towns.get(settlement) else { return held };
        let Some(plan) = stock.0.get(&resource) else { return held };
        let sizes: Vec<u32> = outcomes.0.get(&resource).map(|o| o.blocks.iter().map(|b| b.size).collect()).unwrap_or_default();
        StockPlan::open_to(plan.use_place(local), &sizes, held)
    }
}
