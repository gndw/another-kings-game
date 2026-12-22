use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use serde::Serialize;

use super::MoveReasonView;
use crate::components::*;

pub const RECENT_DAYS: usize = 30;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationView {
    pub days: u32,
    pub arrived: Vec<MigrationGroupView>,
    pub left: Vec<MigrationGroupView>,
    pub coming: Vec<TravelView>,
    pub going: Vec<TravelView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationGroupView {
    pub town: String,
    pub class: String,
    pub reason: MoveReasonView,
    pub households: u32,
    pub people: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TravelView {
    pub town: String,
    pub class: String,
    pub households: u32,
    pub people: u32,
    pub days_left: u32,
}

#[derive(Debug, Clone, Copy, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationSummaryView {
    pub days: u32,
    pub arrived: u32,
    pub left: u32,
    pub left_for_work: u32,
    pub left_unhappy: u32,
}

impl MigrationSummaryView {
    pub fn of(world: &World, settlement: Entity) -> Self {
        let Some(migration) = world.get::<SettlementMigration>(settlement) else { return Self::default() };
        let mut view = MigrationSummaryView { days: migration.days.len().min(RECENT_DAYS) as u32, ..Self::default() };
        for m in migration.last(RECENT_DAYS) {
            match (m.arrived, m.reason) {
                (true, _) => view.arrived += m.people,
                (false, HouseholdMoveReason::Work) => view.left_for_work += m.people,
                (false, HouseholdMoveReason::Unhappy) => view.left_unhappy += m.people,
            }
        }
        view.left = view.left_for_work + view.left_unhappy;
        view
    }
}

impl MigrationView {
    pub fn of_settlement(world: &mut World, settlement_id: &str, days: u32) -> Option<Self> {
        let mut towns = world.query::<(Entity, &SettlementId)>();
        let settlement = towns.iter(world).find(|(_, id)| id.0 == settlement_id)?.0;
        let mut trips = world.query::<(&HouseholdClass, &HouseholdSize, &HouseholdMoving)>();
        let mut coming: BTreeMap<(Entity, Entity), (u32, u32, u32)> = BTreeMap::new();
        let mut going: BTreeMap<(Entity, Entity), (u32, u32, u32)> = BTreeMap::new();
        for (class, size, trip) in trips.iter(world) {
            let (list, town) = match () {
                _ if trip.to == settlement => (&mut coming, trip.from),
                _ if trip.from == settlement => (&mut going, trip.to),
                _ => continue,
            };
            let group = list.entry((town, class.0)).or_insert((0, 0, u32::MAX));
            group.0 += 1;
            group.1 += size.0;
            group.2 = group.2.min(trip.days_left);
        }
        let world = &*world;
        let name = |e: Entity| world.get::<SettlementName>(e).map(|n| n.0.clone());
        let class_name = |e: Entity| world.get::<PopulationName>(e).map(|n| n.0.clone());
        let travel = |list: BTreeMap<(Entity, Entity), (u32, u32, u32)>| -> Vec<TravelView> {
            list.into_iter()
                .filter_map(|((town, class), (households, people, days_left))| {
                    Some(TravelView { town: name(town)?, class: class_name(class)?, households, people, days_left })
                })
                .collect()
        };

        let migration = world.get::<SettlementMigration>(settlement)?;
        let mut arrived: BTreeMap<(Entity, Entity, HouseholdMoveReason), (u32, u32)> = BTreeMap::new();
        let mut left: BTreeMap<(Entity, Entity, HouseholdMoveReason), (u32, u32)> = BTreeMap::new();
        for m in migration.last(days as usize) {
            let group = if m.arrived { &mut arrived } else { &mut left }.entry((m.town, m.class, m.reason)).or_default();
            group.0 += m.households;
            group.1 += m.people;
        }
        let groups = |list: BTreeMap<(Entity, Entity, HouseholdMoveReason), (u32, u32)>| -> Vec<MigrationGroupView> {
            let mut all: Vec<MigrationGroupView> = list
                .into_iter()
                .filter_map(|((town, class, reason), (households, people))| {
                    Some(MigrationGroupView { town: name(town)?, class: class_name(class)?, reason: MoveReasonView::of(reason), households, people })
                })
                .collect();
            all.sort_by(|a, b| b.people.cmp(&a.people).then_with(|| a.town.cmp(&b.town)));
            all
        };
        Some(MigrationView {
            days: migration.days.len().min(days as usize) as u32,
            arrived: groups(arrived),
            left: groups(left),
            coming: travel(coming),
            going: travel(going),
        })
    }
}
