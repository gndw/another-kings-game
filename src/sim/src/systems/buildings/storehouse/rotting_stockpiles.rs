use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::Calendar;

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

        let times = rot_speed(staff.share() * efficiency.0);
        let outside = overflow(&stockpile, capacity.0 * count.0, reserves, provisions);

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

pub fn rot_speed(work: f32) -> f32 {
    1.0 / work.max(1.0 / WORST_ROT)
}

pub fn kept_rooms(capacity: u32, reserves: Option<&BuildingReserves>) -> BTreeMap<Entity, u32> {
    let Some(reserves) = reserves else { return BTreeMap::new() };
    let all: u64 = reserves.0.values().map(|&n| n as u64).sum();
    let scale = |n: u32| if all <= capacity as u64 { n } else { (n as u64 * capacity as u64 / all) as u32 };
    reserves.0.iter().map(|(&r, &n)| (r, scale(n))).filter(|&(_, n)| n > 0).collect()
}

pub fn overflow(
    stockpile: &BuildingStockpile,
    capacity: u32,
    reserves: Option<&BuildingReserves>,
    provisions: Option<&BuildingProvisions>,
) -> BTreeMap<Entity, f32> {
    let rooms = kept_rooms(capacity, reserves);
    let room = |r: Entity| rooms.get(&r).copied().unwrap_or(0);
    let shared = capacity - rooms.values().sum::<u32>();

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

    let over = (all_needed + all_surplus - shared) as f32;
    let of_surplus = (over / all_surplus.max(1) as f32).min(1.0);
    let of_needed = (over - all_surplus as f32).max(0.0) / all_needed.max(1) as f32;
    past.into_iter()
        .map(|(r, needed, surplus)| (r, surplus as f32 * of_surplus + needed as f32 * of_needed))
        .filter(|&(_, n)| n > 0.0)
        .collect()
}
