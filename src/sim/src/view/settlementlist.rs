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
    /// Its people, by population class.
    pub population: Vec<PopulationGroupView>,
    /// How well its people ate today, from 0 to 1.
    pub fed: f32,
    /// How many of its people could work today (the workforce share of each class, scaled by
    /// `fed`), and how many of them its buildings employ.
    pub workforce: u32,
    pub employed: u32,
    /// What it has built, in the order `settlements.ron` lists them.
    pub buildings: Vec<BuildingView>,
    pub stockpile: StockpileView,
}

/// How many people of one population class live in a settlement.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PopulationGroupView {
    /// The class's id and name.
    pub id: String,
    pub name: String,
    pub count: u32,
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
            &SettlementPopulation,
            &SettlementFed,
        )>();
        let mut rows: Vec<Self> = settlements
            .iter(world)
            .filter_map(|(entity, id, name, located_in, kingdom, is_capital, population, fed)| {
                let land = world.entity(located_in.0);
                let buildings = BuildingView::of_settlement(world, entity);
                let workforce = population
                    .0
                    .iter()
                    .map(|g| {
                        let share = world.get::<PopulationWorkforce>(g.population).map_or(0.0, |w| w.0);
                        (g.count as f32 * share * fed.0).floor() as u32
                    })
                    .sum();
                Some(SettlementRowView {
                    id: id.0.clone(),
                    name: name.0.clone(),
                    land_id: land.get::<LandId>()?.0.clone(),
                    land_name: land.get::<LandName>()?.0.clone(),
                    kingdom: kingdom.and_then(|k| KingdomRefView::of(world, k.0)),
                    is_capital,
                    population: population
                        .0
                        .iter()
                        .filter_map(|g| {
                            let p = world.get_entity(g.population).ok()?;
                            Some(PopulationGroupView {
                                id: p.get::<PopulationId>()?.0.clone(),
                                name: p.get::<PopulationName>()?.0.clone(),
                                count: g.count,
                            })
                        })
                        .collect(),
                    fed: fed.0,
                    workforce,
                    employed: buildings.iter().map(|b| b.staff_assigned).sum(),
                    stockpile: StockpileView::of_settlement(world, entity),
                    buildings,
                })
            })
            .collect();
        rows.sort_by(|a, b| a.id.cmp(&b.id));
        rows
    }
}
