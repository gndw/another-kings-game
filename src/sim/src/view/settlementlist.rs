use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use crate::resources::Routes;
use super::{MigrationSummaryView, BalanceView, BuildingView, CoinsView, KingdomRefView, ResourceAmountView, StockpileView, SupplyView};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettlementRowView {
    pub id: String,
    pub name: String,
    pub land_id: String,
    pub land_name: String,
    pub kingdom: Option<KingdomRefView>,
    pub is_capital: bool,
    pub households: HouseholdsView,
    pub buildings: Vec<BuildingView>,
    pub stockpile: StockpileView,
    pub supply: Vec<SupplyView>,
    pub balance: Option<BalanceView>,
    pub days_to: BTreeMap<String, u32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HouseholdsView {
    pub count: u32,
    pub happiness: Option<f32>,
    pub classes: Vec<HouseholdClassView>,
    pub lifestyles: Vec<HouseholdLifestyleView>,
    pub people: u32,
    pub employed: u32,
    pub goods: Vec<ResourceAmountView>,
    pub coins: Vec<CoinsView>,
    pub migration: MigrationSummaryView,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HouseholdClassView {
    pub id: String,
    pub name: String,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HouseholdLifestyleView {
    pub id: String,
    pub name: String,
    pub color: String,
    pub happiness: f32,
    pub count: u32,
}

impl HouseholdsView {
    pub fn of_settlement(world: &World, settlement: Entity) -> Self {
        let mut view = HouseholdsView { count: 0, happiness: None, classes: Vec::new(), lifestyles: Vec::new(), people: 0, employed: 0, goods: Vec::new(), coins: Vec::new(), migration: MigrationSummaryView::of(world, settlement) };
        let mut classes: BTreeMap<Entity, u32> = BTreeMap::new();
        let mut lifestyles: BTreeMap<Entity, u32> = BTreeMap::new();
        let mut goods: BTreeMap<Entity, u32> = BTreeMap::new();
        let mut coins = Coins::new();
        let mut happiness = 0.0f32;
        for household in world.get::<SettlementHouseholds>(settlement).into_iter().flat_map(|h| h.iter()) {
            let h = world.entity(household);
            view.count += 1;
            let size = h.get::<HouseholdSize>().map_or(0, |s| s.0);
            view.people += size;
            happiness += h.get::<HouseholdHappiness>().map_or(0.0, |x| x.0) * size as f32;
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
                    happiness: l.get::<LifestyleHappiness>()?.0,
                    count,
                })
            })
            .fold(Vec::<HouseholdLifestyleView>::new(), |mut all, l| {
                match all.iter_mut().find(|a| a.id == l.id) {
                    Some(a) => a.count += l.count,
                    None => all.push(l),
                }
                all
            });
        view.lifestyles.sort_by(|a, b| b.happiness.total_cmp(&a.happiness).then_with(|| a.name.cmp(&b.name)));
        view.happiness = (view.people > 0).then(|| happiness / view.people as f32);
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
