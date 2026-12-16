//! One row per settlement, for the Settlements screen (`get_settlements`).

use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use crate::resources::Routes;
use super::{BalanceView, BuildingView, CoinsView, KingdomRefView, ResourceAmountView, StockpileView, SupplyView};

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
    /// How many households live there, how many people they are, how they live and what they own.
    pub households: HouseholdsView,
    /// What it has built, in the order `settlements.ron` lists them.
    pub buildings: Vec<BuildingView>,
    pub stockpile: StockpileView,
    /// What the town uses and makes, good by good.
    pub supply: Vec<SupplyView>,
    /// What money it takes in and pays out a day; `None` where no kingdom rules.
    pub balance: Option<BalanceView>,
    /// How many days away every other settlement is along the roads, by id; without those no roads lead to.
    pub days_to: BTreeMap<String, u32>,
}

/// A settlement's households, all together.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HouseholdsView {
    pub count: u32,
    /// How many of each population class, by name.
    pub classes: Vec<HouseholdClassView>,
    /// How many live each lifestyle, the most efficient first.
    pub lifestyles: Vec<HouseholdLifestyleView>,
    /// Everyone in them, working or not.
    pub people: u32,
    /// How many have a job.
    pub employed: u32,
    /// What they own, all together, in `resources.ron` order.
    pub goods: Vec<ResourceAmountView>,
    /// The coins they have, all together.
    pub coins: Vec<CoinsView>,
}

/// How many households of one population class live in a settlement.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HouseholdClassView {
    /// The class's id and name.
    pub id: String,
    pub name: String,
    pub count: u32,
}

/// How many of a settlement's households live one lifestyle.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HouseholdLifestyleView {
    /// The lifestyle's id and name.
    pub id: String,
    pub name: String,
    /// The colour to show it in, as `#rrggbb`.
    pub color: String,
    /// How well it lets one work, 1 being a full day's work.
    pub efficiency: f32,
    pub count: u32,
}

impl HouseholdsView {
    pub fn of_settlement(world: &World, settlement: Entity) -> Self {
        let mut view = HouseholdsView { count: 0, classes: Vec::new(), lifestyles: Vec::new(), people: 0, employed: 0, goods: Vec::new(), coins: Vec::new() };
        let mut classes: BTreeMap<Entity, u32> = BTreeMap::new();
        let mut lifestyles: BTreeMap<Entity, u32> = BTreeMap::new();
        let mut goods: BTreeMap<Entity, u32> = BTreeMap::new();
        let mut coins = Coins::new();
        for household in world.get::<SettlementHouseholds>(settlement).into_iter().flat_map(|h| h.iter()) {
            let h = world.entity(household);
            view.count += 1;
            view.people += h.get::<HouseholdSize>().map_or(0, |s| s.0);
            view.employed += h.contains::<HouseholdJob>() as u32;
            if let Some(class) = h.get::<HouseholdClass>() {
                *classes.entry(class.0).or_default() += 1;
            }
            if let Some(lifestyle) = h.get::<HouseholdLifestyle>() {
                *lifestyles.entry(lifestyle.0).or_default() += 1;
            }
            for (&c, &n) in h.get::<HouseholdCoins>().into_iter().flat_map(|c| &c.0) {
                *coins.entry(c).or_default() += n;
            }
            for (&r, &n) in h.get::<HouseholdInventory>().into_iter().flat_map(|i| &i.0) {
                *goods.entry(r).or_default() += n;
            }
        }
        view.classes = classes
            .into_iter()
            .filter_map(|(class, count)| {
                let p = world.get_entity(class).ok()?;
                Some(HouseholdClassView { id: p.get::<PopulationId>()?.0.clone(), name: p.get::<PopulationName>()?.0.clone(), count })
            })
            .collect();
        view.classes.sort_by(|a, b| a.name.cmp(&b.name));
        view.lifestyles = lifestyles
            .into_iter()
            .filter_map(|(lifestyle, count)| {
                let l = world.get_entity(lifestyle).ok()?;
                Some(HouseholdLifestyleView {
                    id: l.get::<LifestyleId>()?.0.clone(),
                    name: l.get::<LifestyleName>()?.0.clone(),
                    color: l.get::<LifestyleColor>()?.0.clone(),
                    efficiency: l.get::<LifestyleEfficiency>()?.0,
                    count,
                })
            })
            .fold(Vec::<HouseholdLifestyleView>::new(), |mut all, l| {
                // Each class has its own lifestyles; those of the same id are counted together.
                match all.iter_mut().find(|a| a.id == l.id) {
                    Some(a) => a.count += l.count,
                    None => all.push(l),
                }
                all
            });
        view.lifestyles.sort_by(|a, b| b.efficiency.total_cmp(&a.efficiency).then_with(|| a.name.cmp(&b.name)));
        view.coins = CoinsView::of(world, &coins);
        view.goods = ResourceAmountView::listed(world, &goods);
        view
    }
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
                Some(SettlementRowView {
                    id: id.0.clone(),
                    name: name.0.clone(),
                    land_id: land.get::<LandId>()?.0.clone(),
                    land_name: land.get::<LandName>()?.0.clone(),
                    kingdom: kingdom.and_then(|k| KingdomRefView::of(world, k.0)),
                    is_capital,
                    households: HouseholdsView::of_settlement(world, entity),
                    stockpile: StockpileView::of_settlement(world, entity),
                    buildings: BuildingView::of_settlement(world, entity),
                    supply: SupplyView::of_settlement(world, entity),
                    balance: BalanceView::of_settlement(world, entity),
                    days_to: world
                        .resource::<Routes>()
                        .from(entity)
                        .filter_map(|(to, days)| Some((world.get::<SettlementId>(to)?.0.clone(), days)))
                        .collect(),
                })
            })
            .collect();
        rows.sort_by(|a, b| a.id.cmp(&b.id));
        rows
    }
}
