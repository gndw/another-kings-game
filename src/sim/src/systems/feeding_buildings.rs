use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};

/// The town administration's monthly delivery, first in [`OnMonth`](super::OnMonth): it carries
/// what each building needs this month from the storehouses into that building's internal
/// storage.
///
/// The administration feeds itself first. If it then holds all it needs (so it will work this
/// month), it goes through the settlement's buildings in list order and tops each one up to what
/// it needs: its own `consumes` plus its workers' needs, less what it already holds. A building
/// gets all of that, taken from the first storehouses first, or, if the storehouses hold too
/// little, nothing. A settlement whose administration can't be fed feeds no one. Writes
/// `Delivered` for every storehouse drawn on.
pub fn feeding_buildings(
    settlements: Query<&SettlementBuildings>,
    buildings: Query<(&BuildingOfKind, &BuildingLevel)>,
    kinds: Query<(
        &BuildingKindUpgrades,
        Option<&BuildingKindConsumes>,
        Option<&BuildingKindWorkers>,
        Option<&BuildingKindInternalStorage>,
        Option<&BuildingKindCapacity>,
        Has<BuildingKindAdministration>,
    )>,
    populations: Query<&PopulationNeeds>,
    mut stockpiles: Query<&mut BuildingStockpile>,
    mut internals: Query<&mut BuildingInternalStorage>,
    mut log: MessageWriter<ActionMessage>,
) {
    let needs_of = |p: Entity| populations.get(p).ok().map(|n| n.0.as_slice());
    for settlement_buildings in &settlements {
        // The settlement's storehouses, in order, and what each building needs this month.
        let mut stores = Vec::new();
        let mut needing = Vec::new();
        let mut administration = None;
        for building in settlement_buildings.iter() {
            let Ok((of_kind, level)) = buildings.get(building) else { continue };
            let Ok((upgrades, consumes, workers, internal, capacity, administers)) = kinds.get(of_kind.0) else { continue };
            let Some(m) = upgrades.multipliers(level.0) else { continue };
            if capacity.is_some() && stockpiles.contains(building) {
                stores.push(building);
            }
            let needs = monthly_needs(consumes, workers, m, needs_of);
            let item = (building, needs, internal.map(|i| (i.clone(), m)));
            if administers && administration.is_none() {
                administration = Some(item);
            } else {
                needing.push(item);
            }
        }
        let Some(administration) = administration else { continue };

        // The administration feeds itself first, and feeds the rest only if it will work.
        if deliver(&administration, &stores, &mut stockpiles, &mut internals, &mut log) {
            for item in &needing {
                deliver(item, &stores, &mut stockpiles, &mut internals, &mut log);
            }
        }
    }
}

/// A building, what it needs this month, and its kind's internal storage at its level.
type Needing = (Entity, Vec<(Entity, u32)>, Option<(BuildingKindInternalStorage, LevelMultipliers)>);

/// Top `building` up to its needs from `stores` (in order): all it lacks, or nothing if the
/// stores hold too little. Returns whether it now holds all it needs.
fn deliver(
    (building, needs, internal): &Needing,
    stores: &[Entity],
    stockpiles: &mut Query<&mut BuildingStockpile>,
    internals: &mut Query<&mut BuildingInternalStorage>,
    log: &mut MessageWriter<ActionMessage>,
) -> bool {
    if needs.is_empty() {
        return true;
    }
    let Some((kind_storage, m)) = internal else { return false };
    let Ok(mut storage) = internals.get_mut(*building) else { return false };
    // What it lacks of each need (validation makes sure each need fits its internal storage).
    let lacks: Vec<(Entity, u32)> =
        needs.iter().map(|&(r, n)| (r, n.saturating_sub(storage.get(r)))).filter(|&(_, n)| n > 0).collect();
    let held = |r: Entity| -> u32 { stores.iter().filter_map(|&s| stockpiles.get(s).ok()).map(|s| s.get(r)).sum() };
    if !lacks.iter().all(|&(r, n)| held(r) >= n) {
        return false;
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
    true
}
