use bevy_ecs::prelude::*;

use crate::components::*;
use crate::events::BuildingProduced;

/// What a town administration can do with goods a building has produced. For now it can only
/// store them; selling, shipping and the like come later, as more variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogisticsAction {
    /// Put them into the settlement's storehouses, the first with room first.
    Store,
}

/// The administration's choice for `amount` of `resource` from `building`.
pub fn deciding_logistics(_building: Entity, _resource: Entity, _amount: u32) -> LogisticsAction {
    LogisticsAction::Store
}

/// Observer of [`BuildingProduced`]: the town administration of the building's settlement, if it
/// is active this month, collects what the building holds of each resource it produced (this
/// month's output and anything left from before) and does what [`deciding_logistics`] says with
/// it. What it can't place stays in the building's internal storage for next time. An inactive
/// administration collects nothing.
pub fn administering_production(
    produced: On<BuildingProduced>,
    owners: Query<&BuildingSettlement>,
    settlements: Query<&SettlementBuildings>,
    buildings: Query<(&BuildingOfKind, &BuildingLevel, &BuildingStatus)>,
    kinds: Query<(&BuildingKindUpgrades, Option<&BuildingKindCapacity>, Has<BuildingKindAdministration>)>,
    mut stockpiles: Query<&mut BuildingStockpile>,
    mut internals: Query<&mut BuildingInternalStorage>,
) {
    let building = produced.entity;
    let Ok(owner) = owners.get(building) else { return };
    let Ok(settlement_buildings) = settlements.get(owner.0) else { return };

    let mut active_administration = false;
    let mut stores = Vec::new();
    for b in settlement_buildings.iter() {
        let Ok((of_kind, level, status)) = buildings.get(b) else { continue };
        let Ok((upgrades, capacity, administers)) = kinds.get(of_kind.0) else { continue };
        if administers && *status == BuildingStatus::Active {
            active_administration = true;
        }
        if let (Some(c), Some(m)) = (capacity, upgrades.multipliers(level.0)) {
            stores.push((b, scale(c.0, m.capacity)));
        }
    }
    if !active_administration {
        return;
    }

    let Ok(mut storage) = internals.get_mut(building) else { return };
    for good in &produced.goods {
        let held = storage.get(good.resource);
        if held == 0 {
            continue;
        }
        match deciding_logistics(building, good.resource, held) {
            LogisticsAction::Store => {
                let mut left = held;
                for &(store, capacity) in &stores {
                    if let Ok(mut stockpile) = stockpiles.get_mut(store) {
                        left -= stockpile.put(good.resource, left, capacity);
                    }
                }
                storage.take(good.resource, held - left);
            }
        }
    }
}
