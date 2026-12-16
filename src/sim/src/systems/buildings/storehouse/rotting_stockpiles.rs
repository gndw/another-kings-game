use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::Calendar;

/// Goods nobody looks after rot this many times as fast as in storehouses with all their workers at
/// efficiency 1, and never faster.
const WORST_ROT: f32 = 5.0;

pub fn rotting_stockpiles(
    calendar: Res<Calendar>,
    rots: Query<&ResourceRot>,
    kinds: Query<(&BuildingKindCapacity, &BuildingKindOverflowLoss)>,
    mut stores: Query<(
        Entity,
        &BuildingOfKind,
        &BuildingCount,
        &BuildingStaff,
        &BuildingEfficiency,
        Option<&BuildingReserves>,
        Option<&BuildingProvisions>,
        &mut BuildingStockpile,
        &mut BuildingRot,
    )>,
    mut log: MessageWriter<ActionMessage>,
) {
    for (building, of_kind, count, staff, efficiency, reserves, provisions, mut stockpile, mut rot) in &mut stores {
        let Ok((capacity, loss)) = kinds.get(of_kind.0) else { continue };

        // The fewer and the poorer its workers, the faster goods rot. What doesn't fit lies outside, where
        // no one can keep it.
        let times = rot_speed(staff.share() * efficiency.0);
        let outside = overflow(&stockpile, capacity.0 * count.0, reserves, provisions);

        // Lose a day's part of the yearly share of what is indoors, and far more of what is outside. What is
        // less than one whole good is kept for tomorrow, so small stocks rot too.
        let mut lost = Vec::new();
        let held: Vec<(Entity, u32)> = stockpile.0.iter().map(|(&r, &n)| (r, n)).collect();
        for (resource, held) in held {
            let outside = outside.get(&resource).copied().unwrap_or(0.0);
            let yearly = rots.get(resource).map_or(0.0, |r| r.0);
            let indoors = (held as f32 - outside).max(0.0);
            let today = indoors * yearly / calendar.year_days() as f32 * times + outside * loss.0;
            let owed = rot.0.entry(resource).or_default();
            *owed += today;
            let whole = owed.floor();
            *owed -= whole;
            lost.push((resource, stockpile.take(resource, whole as u32)));
        }
        log.write_batch(ActionMessage::of(building, lost, Action::Rotted));
    }
}

/// How many times as fast goods rot in storehouses that get this share of a full day's `work` done.
pub fn rot_speed(work: f32) -> f32 {
    1.0 / work.max(1.0 / WORST_ROT)
}

/// The room kept for each resource alone in storehouses that hold `capacity`, by resource: as much as the town keeps
/// in reserve of it (its `reserves`), so other goods can't fill it. When the reserves together are more than the
/// capacity, each gets the same share of it.
pub fn kept_rooms(capacity: u32, reserves: Option<&BuildingReserves>) -> BTreeMap<Entity, u32> {
    let Some(reserves) = reserves else { return BTreeMap::new() };
    let all: u64 = reserves.0.values().map(|&n| n as u64).sum();
    let scale = |n: u32| if all <= capacity as u64 { n } else { (n as u64 * capacity as u64 / all) as u32 };
    reserves.0.iter().map(|(&r, &n)| (r, scale(n))).filter(|&(_, n)| n > 0).collect()
}

/// What lies outside storehouses that hold more than fits, by resource; empty if all fits. Each good fills the room
/// kept for its reserve first (`kept_rooms`); the rest of it goes into the room all goods share. When that is too
/// small, what the town needs until the next harvest (its `provisions`) is kept indoors, so its surplus is left out
/// first, the same share of every good's; only when that isn't enough, the same share of the rest too.
pub fn overflow(
    stockpile: &BuildingStockpile,
    capacity: u32,
    reserves: Option<&BuildingReserves>,
    provisions: Option<&BuildingProvisions>,
) -> BTreeMap<Entity, f32> {
    let rooms = kept_rooms(capacity, reserves);
    let room = |r: Entity| rooms.get(&r).copied().unwrap_or(0);
    let shared = capacity - rooms.values().sum::<u32>();

    // What doesn't fit in each good's own room: how much of it the town needs, and how much is surplus.
    let past: Vec<(Entity, u32, u32)> = stockpile
        .0
        .iter()
        .map(|(&r, &held)| {
            let needed = provisions.and_then(|p| p.0.get(&r)).map_or(0, |&n| n.min(held)).saturating_sub(room(r));
            (r, needed, held.saturating_sub(room(r)) - needed)
        })
        .collect();
    let all_needed: u32 = past.iter().map(|&(_, needed, _)| needed).sum();
    let all_surplus: u32 = past.iter().map(|&(_, _, surplus)| surplus).sum();
    if all_needed + all_surplus <= shared {
        return BTreeMap::new();
    }

    // What the shared room can't take either lies outside, the surplus first.
    let over = (all_needed + all_surplus - shared) as f32;
    let of_surplus = (over / all_surplus.max(1) as f32).min(1.0);
    let of_needed = (over - all_surplus as f32).max(0.0) / all_needed.max(1) as f32;
    past.into_iter()
        .map(|(r, needed, surplus)| (r, surplus as f32 * of_surplus + needed as f32 * of_needed))
        .filter(|&(_, n)| n > 0.0)
        .collect()
}
