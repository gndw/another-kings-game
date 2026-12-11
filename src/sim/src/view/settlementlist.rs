//! One row per settlement, for the Settlements screen (`get_settlements`).

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use super::{BuildingView, KingdomRefView, StockpileView};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettlementRowView {
    pub id: String,
    pub name: String,
    pub land_id: String,
    pub land_name: String,
    /// The kingdom holding this settlement; `None` when unclaimed.
    pub kingdom: Option<KingdomRefView>,
    /// Whether it is the capital of a kingdom.
    pub is_capital: bool,
    /// What it has built, in the order `settlements.ron` lists them.
    pub buildings: Vec<BuildingView>,
    pub stockpile: StockpileView,
}

impl SettlementRowView {
    pub fn all(world: &mut World) -> Vec<Self> {
        let mut settlements = world.query::<(
            Entity,
            &SettlementId,
            &SettlementName,
            &SettlementLocatedIn,
            Option<&SettlementKingdom>,
            Has<SettlementCapitalOf>,
        )>();
        let mut rows: Vec<Self> = settlements
            .iter(world)
            .filter_map(|(entity, id, name, located_in, kingdom, is_capital)| {
                let land = world.entity(located_in.0);
                let buildings = BuildingView::of_settlement(world, entity);
                Some(SettlementRowView {
                    id: id.0.clone(),
                    name: name.0.clone(),
                    land_id: land.get::<LandId>()?.0.clone(),
                    land_name: land.get::<LandName>()?.0.clone(),
                    kingdom: kingdom.and_then(|k| KingdomRefView::of(world, k.0)),
                    is_capital,
                    stockpile: StockpileView::of(world, entity, &buildings),
                    buildings,
                })
            })
            .collect();
        rows.sort_by(|a, b| a.id.cmp(&b.id));
        rows
    }
}
