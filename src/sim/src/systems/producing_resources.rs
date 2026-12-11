use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;

/// The monthly work of every settlement, in the [`OnMonth`](super::OnMonth) schedule (the first
/// day of each month). Goods are kept in the settlement's storage buildings, each up to its own
/// capacity; buildings draw on them and fill them in the order the settlement lists them.
///
/// 1. Feed: each building, in order, takes what it needs from the storage buildings: its own
///    `consumes` plus what its workers need (their population class's needs times their count).
///    If the stores hold all of it between them it is `Active`; if not it takes nothing and is
///    `Inactive` for the month.
/// 2. Produce: each active building puts its output into the first storage building with room,
///    then the next, until all are full. What doesn't fit is lost.
///
/// Feeding comes first, so this month's harvest feeds next month's workers.
pub fn producing_resources(
    settlements: Query<&SettlementBuildings>,
    mut buildings: Query<(&BuildingOfKind, &BuildingLevel, &mut BuildingStatus, Option<&mut BuildingStockpile>)>,
    kinds: Query<(
        &BuildingKindUpgrades,
        Option<&BuildingKindProduces>,
        Option<&BuildingKindConsumes>,
        Option<&BuildingKindWorkers>,
        Option<&BuildingKindCapacity>,
    )>,
    populations: Query<&PopulationNeeds>,
) {
    let needs_of = |p: Entity| populations.get(p).ok().map(|n| n.0.as_slice());
    for settlement_buildings in &settlements {
        // This settlement's storage, in order: (building, capacity, goods), worked on here and
        // written back at the end.
        let mut stores: Vec<(Entity, u32, BTreeMap<Entity, u32>)> = Vec::new();
        // What each building does this month: (building, consumes, produces), scaled to its level.
        let mut work = Vec::new();
        for building in settlement_buildings.iter() {
            let Ok((of_kind, level, _, stockpile)) = buildings.get(building) else { continue };
            let Ok((upgrades, produces, consumes, workers, capacity)) = kinds.get(of_kind.0) else { continue };
            let Some(m) = upgrades.multipliers(level.0) else { continue };
            if let (Some(c), Some(s)) = (capacity, stockpile) {
                stores.push((building, scale(c.0, m.capacity), s.0.clone()));
            }
            let needs = monthly_needs(consumes, workers, m, needs_of);
            let makes: Vec<(Entity, u32)> =
                produces.map(|p| p.0.iter().map(|a| (a.resource, scale(a.amount, m.output))).collect()).unwrap_or_default();
            work.push((building, needs, makes));
        }

        let held = |stores: &[(Entity, u32, BTreeMap<Entity, u32>)], r: Entity| -> u32 {
            stores.iter().map(|(_, _, goods)| goods.get(&r).copied().unwrap_or(0)).sum()
        };

        let mut active = Vec::new();
        for (building, needs, makes) in work {
            let fed = needs.iter().all(|&(r, n)| held(&stores, r) >= n);
            if fed {
                for &(r, n) in &needs {
                    let mut owed = n;
                    for (_, _, goods) in stores.iter_mut() {
                        let have = goods.entry(r).or_default();
                        let take = owed.min(*have);
                        *have -= take;
                        owed -= take;
                    }
                }
                active.push(makes);
            }
            if let Ok((_, _, mut status, _)) = buildings.get_mut(building) {
                *status = if fed { BuildingStatus::Active } else { BuildingStatus::Inactive };
            }
        }

        for makes in active {
            for (r, n) in makes {
                let mut left = n;
                for (_, capacity, goods) in stores.iter_mut() {
                    let room = capacity.saturating_sub(goods.values().sum());
                    let put = left.min(room);
                    if put > 0 {
                        *goods.entry(r).or_default() += put;
                        left -= put;
                    }
                }
            }
        }

        for (building, _, mut goods) in stores {
            goods.retain(|_, n| *n > 0);
            if let Ok((_, _, _, Some(mut stockpile))) = buildings.get_mut(building) {
                stockpile.0 = goods;
            }
        }
    }
}
