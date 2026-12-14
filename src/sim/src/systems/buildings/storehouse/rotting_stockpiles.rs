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
        Option<&BuildingProvisions>,
        &mut BuildingStockpile,
        &mut BuildingRot,
    )>,
    mut log: MessageWriter<ActionMessage>,
) {
    for (building, of_kind, count, staff, efficiency, provisions, mut stockpile, mut rot) in &mut stores {
        let Ok((capacity, loss)) = kinds.get(of_kind.0) else { continue };

        // The fewer and the poorer its workers, the faster goods rot. What doesn't fit lies outside, where
        // no one can keep it.
        let times = rot_speed(staff.share() * efficiency.0);
        let outside = overflow(&stockpile, capacity.0 * count.0, provisions);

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

/// What lies outside storehouses that hold more than their `capacity`, by resource; empty if all fits. What the
/// town needs until the next harvest (its `provisions`) is kept indoors, so its surplus is left out first, the
/// same share of every good's; only when that isn't enough, the same share of the rest too.
pub fn overflow(stockpile: &BuildingStockpile, capacity: u32, provisions: Option<&BuildingProvisions>) -> BTreeMap<Entity, f32> {
    let total = stockpile.total();
    if total <= capacity {
        return BTreeMap::new();
    }
    let over = (total - capacity) as f32;
    let needed = |r: Entity, held: u32| provisions.and_then(|p| p.0.get(&r)).map_or(0, |&n| n.min(held));
    let all_needed: u32 = stockpile.0.iter().map(|(&r, &n)| needed(r, n)).sum();
    let all_surplus = (total - all_needed) as f32;
    let of_surplus = (over / all_surplus.max(1.0)).min(1.0);
    let of_needed = (over - all_surplus).max(0.0) / all_needed.max(1) as f32;
    stockpile
        .0
        .iter()
        .map(|(&r, &held)| {
            let needed = needed(r, held);
            (r, (held - needed) as f32 * of_surplus + needed as f32 * of_needed)
        })
        .filter(|&(_, n)| n > 0.0)
        .collect()
}
