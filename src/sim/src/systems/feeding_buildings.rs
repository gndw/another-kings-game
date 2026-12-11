use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};

/// The town administration's daily delivery, in [`OnDay`](super::OnDay) after the buildings are
/// staffed: if the administration has its workers, it carries what each building consumes today
/// from the storehouses into that building's internal storage, in list order. A building gets
/// all it lacks, from the first storehouses first, or, if they hold too little, nothing. Writes
/// `Delivered` for every storehouse drawn on. (Workers eat as part of the population, not here.)
pub fn feeding_buildings(
    settlements: Query<&SettlementBuildings>,
    buildings: Query<(&BuildingOfKind, &BuildingLevel, &BuildingCount, &BuildingStaff)>,
    kinds: Query<(
        &BuildingKindUpgrades,
        Option<&BuildingKindConsumes>,
        Option<&BuildingKindInternalStorage>,
        Has<BuildingKindAdministration>,
    )>,
    mut stockpiles: Query<&mut BuildingStockpile>,
    mut internals: Query<&mut BuildingInternalStorage>,
    mut log: MessageWriter<ActionMessage>,
) {
    for settlement_buildings in &settlements {
        let stores: Vec<Entity> = settlement_buildings.iter().filter(|&b| stockpiles.contains(b)).collect();
        let mut needing = Vec::new();
        let mut working = false;
        for building in settlement_buildings.iter() {
            let Ok((of_kind, level, count, staff)) = buildings.get(building) else { continue };
            let Ok((upgrades, consumes, internal, administers)) = kinds.get(of_kind.0) else { continue };
            let Some(m) = upgrades.scaled(level.0, count.0) else { continue };
            if administers && staff.assigned > 0 {
                working = true;
            }
            let needs = daily_needs(consumes, m);
            if let (false, Some(internal)) = (needs.is_empty(), internal) {
                needing.push((building, needs, internal.clone(), m));
            }
        }
        if !working {
            continue;
        }
        for item in &needing {
            deliver(item, &stores, &mut stockpiles, &mut internals, &mut log);
        }
    }
}

/// A building, what it consumes today, and its kind's internal storage with its multipliers.
type Needing = (Entity, Vec<(Entity, u32)>, BuildingKindInternalStorage, LevelMultipliers);

/// Top `building` up to its needs from `stores` (in order): all it lacks, or nothing if the
/// stores hold too little.
fn deliver(
    (building, needs, kind_storage, m): &Needing,
    stores: &[Entity],
    stockpiles: &mut Query<&mut BuildingStockpile>,
    internals: &mut Query<&mut BuildingInternalStorage>,
    log: &mut MessageWriter<ActionMessage>,
) {
    let Ok(mut storage) = internals.get_mut(*building) else { return };
    // What it lacks of each need (validation makes sure each need fits its internal storage).
    let lacks: Vec<(Entity, u32)> =
        needs.iter().map(|&(r, n)| (r, n.saturating_sub(storage.get(r)))).filter(|&(_, n)| n > 0).collect();
    let held = |r: Entity| -> u32 { stores.iter().filter_map(|&s| stockpiles.get(s).ok()).map(|s| s.get(r)).sum() };
    if !lacks.iter().all(|&(r, n)| held(r) >= n) {
        return;
    }
    // What each store gave, resource by resource.
    let mut given: Vec<Vec<(Entity, u32)>> = vec![Vec::new(); stores.len()];
    for (r, n) in lacks {
        let mut owed = n;
        for (i, &store) in stores.iter().enumerate() {
            if let Ok(mut stockpile) = stockpiles.get_mut(store) {
                let took = stockpile.take(r, owed);
                owed -= took;
                given[i].push((r, took));
            }
        }
        storage.put(r, n - owed, kind_storage.capacity(r, *m));
    }
    for (&store, goods) in stores.iter().zip(given) {
        log.write_batch(ActionMessage::of(store, goods, |goods| Action::Delivered { to: *building, goods }));
    }
}
