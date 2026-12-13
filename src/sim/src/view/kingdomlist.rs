//! One row per kingdom, for the Kingdoms screen (`get_kingdoms`).

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use super::{CoinsView, MarketView};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KingdomRowView {
    pub id: String,
    pub name: String,
    pub capital_id: String,
    pub capital_name: String,
    pub land_count: usize,
    pub settlement_count: usize,
    /// The coins in its steward's office.
    pub treasury: Vec<CoinsView>,
    /// What it offers other kingdoms and wants from them today; `None` without a steward's office.
    pub market: Option<MarketView>,
}

impl KingdomRowView {
    pub fn all(world: &mut World) -> Vec<Self> {
        let mut kingdoms = world.query::<(
            &KingdomId,
            &KingdomName,
            &KingdomCapital,
            Option<&KingdomLands>,
            Option<&KingdomSettlements>,
        )>();
        let mut rows: Vec<Self> = kingdoms
            .iter(world)
            .filter_map(|(id, name, capital, lands, settlements)| {
                let capital = world.get_entity(capital.0).ok()?;
                let office = capital
                    .get::<SettlementBuildings>()
                    .into_iter()
                    .flat_map(|bs| bs.iter())
                    .find(|&b| world.get::<BuildingTreasury>(b).is_some());
                Some(KingdomRowView {
                    id: id.0.clone(),
                    name: name.0.clone(),
                    capital_id: capital.get::<SettlementId>()?.0.clone(),
                    capital_name: capital.get::<SettlementName>()?.0.clone(),
                    land_count: lands.map_or(0, |l| l.lands().len()),
                    settlement_count: settlements.map_or(0, |s| s.settlements().len()),
                    treasury: office
                        .and_then(|b| world.get::<BuildingTreasury>(b))
                        .map(|t| CoinsView::of(world, &t.0))
                        .unwrap_or_default(),
                    market: office.and_then(|b| world.get::<BuildingMarket>(b)).map(|m| MarketView::of(world, m)),
                })
            })
            .collect();
        rows.sort_by(|a, b| a.id.cmp(&b.id));
        rows
    }
}
