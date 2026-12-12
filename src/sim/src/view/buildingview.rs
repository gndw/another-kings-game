//! Buildings as the UI sees them: a settlement's buildings (`BuildingView`, in the settlement
//! views), and short references to kinds of building (`BuildingKindRefView`, in the ground views).

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::components::*;
use super::{ResourceAmountView, ResourceRefView, StockpileView};

/// A short reference to a kind of building, with what it produces.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingKindRefView {
    pub id: String,
    pub name: String,
    /// Empty for storage.
    pub produces: Vec<ResourceRefView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingView {
    pub kind: BuildingKindRefView,
    /// The id of the ground it stands on; `None` if it needs none.
    pub ground_id: Option<String>,
    /// How many of them the settlement has; every amount here is for all of them together.
    pub count: u32,
    pub status: BuildingStatusView,
    /// Acres of its ground it takes; `None` if it needs no ground.
    pub acres: Option<u32>,
    /// How much it stores; `None` if it stores nothing.
    pub capacity: Option<u32>,
    /// What it holds now, out of `capacity`; `None` if it stores nothing.
    pub stockpile: Option<StockpileView>,
    /// Whether it is the town administration, which runs the settlement's logistics.
    pub administers: bool,
    /// For the town administration: what its town wants from the rest of the kingdom (how far
    /// its storehouses are below its reserve). Empty otherwise.
    pub demands: Vec<ResourceAmountView>,
    /// Whether it is the steward's office, which runs the kingdom's trade.
    pub stewards: bool,
    /// What it holds of its own, resource by resource, what it produces first;
    /// empty if it has no internal storage.
    pub internal_storage: Vec<InternalStorageView>,
    /// What it produces each day, while active.
    pub produces: Vec<ResourceAmountView>,
    /// Who works it: how many of each class it needs.
    pub workers: Vec<WorkersView>,
    /// How many workers it got today, out of how many it needs.
    pub staff_assigned: u32,
    pub staff_needed: u32,
    /// What it consumes each day to stay active (its workers eat as part of the
    /// population).
    pub consumes: Vec<ResourceAmountView>,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BuildingStatusView {
    Active,
    Inactive,
}

/// What a building holds of one resource in its internal storage, out of its room for it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InternalStorageView {
    /// The resource's id and name.
    pub id: String,
    pub name: String,
    pub amount: u32,
    pub capacity: u32,
}

/// Some workers of one population class.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkersView {
    /// The population class's id and name.
    pub id: String,
    pub name: String,
    pub count: u32,
}

impl BuildingKindRefView {
    pub fn of(world: &World, kind: Entity) -> Option<Self> {
        let e = world.get_entity(kind).ok()?;
        Some(BuildingKindRefView {
            id: e.get::<BuildingKindId>()?.0.clone(),
            name: e.get::<BuildingKindName>()?.0.clone(),
            produces: e
                .get::<BuildingKindProduces>()
                .map(|p| p.0.iter().filter_map(|a| ResourceRefView::of(world, a.resource)).collect())
                .unwrap_or_default(),
        })
    }
}

impl BuildingView {
    pub fn of(world: &World, building: Entity) -> Option<Self> {
        let b = world.get_entity(building).ok()?;
        let count = b.get::<BuildingCount>()?.0;
        let staff = b.get::<BuildingStaff>().copied().unwrap_or_default();
        let kind_entity = b.get::<BuildingOfKind>()?.0;
        let kind = world.get_entity(kind_entity).ok()?;
        Some(BuildingView {
            kind: BuildingKindRefView::of(world, kind_entity)?,
            ground_id: kind
                .get::<BuildingKindGround>()
                .and_then(|g| world.get::<GroundId>(g.0))
                .map(|id| id.0.clone()),
            count,
            status: match b.get::<BuildingStatus>().copied().unwrap_or_default() {
                BuildingStatus::Active => BuildingStatusView::Active,
                BuildingStatus::Inactive => BuildingStatusView::Inactive,
            },
            acres: kind.get::<BuildingKindAcres>().map(|a| a.0 * count),
            capacity: kind.get::<BuildingKindCapacity>().map(|c| c.0 * count),
            stockpile: kind.get::<BuildingKindCapacity>().zip(b.get::<BuildingStockpile>()).map(|(c, s)| {
                StockpileView::new(world, c.0 * count, &s.0)
            }),
            administers: kind.contains::<BuildingKindAdministration>(),
            demands: b
                .get::<BuildingDemands>()
                .map(|d| {
                    let mut list: Vec<_> = d.0.iter().map(|(&r, &n)| (world.get::<ResourceOrder>(r).map_or(usize::MAX, |o| o.0), r, n)).collect();
                    list.sort();
                    list.into_iter().filter_map(|(_, r, n)| ResourceAmountView::of(world, r, n)).collect()
                })
                .unwrap_or_default(),
            stewards: kind.contains::<BuildingKindStewardship>(),
            internal_storage: kind
                .get::<BuildingKindInternalStorage>()
                .map(|kind_storage| {
                    let held = b.get::<BuildingInternalStorage>();
                    kind_storage
                        .0
                        .iter()
                        .filter_map(|a| {
                            let r = ResourceRefView::of(world, a.resource)?;
                            Some(InternalStorageView {
                                id: r.id,
                                name: r.name,
                                amount: held.map_or(0, |h| h.get(a.resource)),
                                capacity: kind_storage.capacity(a.resource, count),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default(),
            produces: kind
                .get::<BuildingKindProduces>()
                .map(|p| p.0.iter().filter_map(|a| ResourceAmountView::of(world, a.resource, a.amount * count)).collect())
                .unwrap_or_default(),
            workers: kind
                .get::<BuildingKindWorkers>()
                .map(|w| {
                    w.0.iter()
                        .filter_map(|g| {
                            let p = world.get_entity(g.population).ok()?;
                            Some(WorkersView {
                                id: p.get::<PopulationId>()?.0.clone(),
                                name: p.get::<PopulationName>()?.0.clone(),
                                count: g.count * count,
                            })
                        })
                        .collect()
                })
                .unwrap_or_default(),
            staff_assigned: staff.assigned,
            staff_needed: staff.needed,
            consumes: daily_needs(kind.get::<BuildingKindConsumes>(), count)
                .into_iter()
                .filter_map(|(r, n)| ResourceAmountView::of(world, r, n))
                .collect(),
        })
    }

    /// Every building of a settlement, in the order `settlements.ron` lists them.
    pub fn of_settlement(world: &World, settlement: Entity) -> Vec<Self> {
        world
            .get::<SettlementBuildings>(settlement)
            .map(|bs| bs.iter().filter_map(|b| Self::of(world, b)).collect())
            .unwrap_or_default()
    }
}
