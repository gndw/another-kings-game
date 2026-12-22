use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage, Moved};
use crate::resources::{GameDate, Routes};

const WEEK: u32 = 7;
const HAPPINESS_FLOOR: f32 = 0.5;

struct Leaver {
    reason: HouseholdMoveReason,
    happiness: f32,
    household: Entity,
    size: u32,
}

pub fn migrating_households(
    mut commands: Commands,
    date: Res<GameDate>,
    routes: Res<Routes>,
    mut log: MessageWriter<ActionMessage>,
    mut towns: Query<(Entity, &SettlementBuildings, Option<&SettlementHouseholds>, Option<&SettlementKingdom>, &mut SettlementMigration)>,
    buildings: Query<(&BuildingOfKind, &BuildingCount, Option<&BuildingHouseholds>)>,
    kinds: Query<Option<&BuildingKindWorkers>>,
    mut households: Query<(&HouseholdClass, &HouseholdSize, &HouseholdHappiness, Has<HouseholdJob>, &mut HouseholdJobless)>,
    classes: Query<&HouseholdClass>,
    moving: Query<(&HouseholdClass, &HouseholdMoving)>,
    populations: Query<&PopulationMigration>,
    pacts: Query<&KingdomPacts>,
) {
    for (_, _, list, _, _) in &towns {
        for h in list.into_iter().flat_map(|l| l.iter()) {
            if let Ok((_, _, _, job, mut jobless)) = households.get_mut(h) {
                jobless.0 = if job { 0 } else { jobless.0 + 1 };
            }
        }
    }
    if (date.day - 1) % WEEK != 0 {
        return;
    }

    let mut info: BTreeMap<Entity, (Option<Entity>, f32)> = BTreeMap::new();
    let mut room: BTreeMap<(Entity, Entity), i64> = BTreeMap::new();
    let mut leavers: BTreeMap<(Entity, Entity), Vec<Leaver>> = BTreeMap::new();
    for (town, list, residents, kingdom, _) in &towns {
        for b in list.iter() {
            let Ok((kind, count, working)) = buildings.get(b) else { continue };
            let Ok(workers) = kinds.get(kind.0) else { continue };
            for (class, n) in workers_needed(workers, count.0) {
                let kept = working.map_or(0, |w| w.iter().filter(|&h| classes.get(h).is_ok_and(|c| c.0 == class)).count() as u32);
                *room.entry((town, class)).or_default() += n.saturating_sub(kept) as i64;
            }
        }
        let mut weighted = 0.0;
        let mut people = 0;
        for h in residents.into_iter().flat_map(|r| r.iter()) {
            let Ok((class, size, happiness, job, jobless)) = households.get(h) else { continue };
            people += size.0;
            weighted += happiness.0 * size.0 as f32;
            if !job {
                *room.entry((town, class.0)).or_default() -= 1;
            }
            let Ok(m) = populations.get(class.0) else { continue };
            let reason = match () {
                _ if !job && jobless.0 >= m.jobless_days => HouseholdMoveReason::Work,
                _ if job && happiness.0 < m.unhappy_below => HouseholdMoveReason::Unhappy,
                _ => continue,
            };
            leavers.entry((town, class.0)).or_default().push(Leaver { reason, happiness: happiness.0, household: h, size: size.0 });
        }
        info.insert(town, (kingdom.map(|k| k.0), if people > 0 { weighted / people as f32 } else { 0.0 }));
    }
    for (class, m) in &moving {
        *room.entry((m.to, class.0)).or_default() -= 1;
    }

    let foreign = |a: Option<Entity>, b: Option<Entity>| match (a, b) {
        (Some(x), Some(y)) if x == y => Some(false),
        (Some(x), Some(y)) if pacts.get(x).is_ok_and(|p| p.0.contains(&y)) => Some(true),
        _ => None,
    };
    let mut moves: BTreeMap<(Entity, Entity, Entity, HouseholdMoveReason), (u32, u32)> = BTreeMap::new();
    for ((from, class), mut list) in leavers {
        let Ok(m) = populations.get(class) else { continue };
        list.sort_by(|a, b| a.reason.cmp(&b.reason).then(a.happiness.total_cmp(&b.happiness)).then(a.household.cmp(&b.household)));
        let quota = (list.len() as u32 * m.leaving_share).div_ceil(100);
        let kingdom = info.get(&from).and_then(|i| i.0);
        let mut gone = 0;
        for leaver in list {
            if gone == quota {
                break;
            }
            let best = info
                .iter()
                .filter(|&(&to, _)| to != from)
                .filter_map(|(&to, &(other, happiness))| {
                    let days = routes.days(from, to)?;
                    let abroad = foreign(kingdom, other)?;
                    let open = room.get(&(to, class)).copied().unwrap_or(0);
                    if open <= 0 || (leaver.reason == HouseholdMoveReason::Unhappy && happiness < leaver.happiness + m.happier_by) {
                        return None;
                    }
                    let welcome = if abroad { m.foreign as f32 / 100.0 } else { 1.0 };
                    let score = open as f32 * (HAPPINESS_FLOOR + happiness) / days.max(1) as f32 * welcome;
                    (score > 0.0).then_some((score, days, to))
                })
                .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)).then(b.2.cmp(&a.2)));
            let Some((_, days, to)) = best else { continue };
            *room.entry((to, class)).or_default() -= 1;
            commands
                .entity(leaver.household)
                .remove::<(HouseholdSettlement, HouseholdJob)>()
                .insert(HouseholdMoving { from, to, days_left: days.max(1), reason: leaver.reason });
            let moved = moves.entry((from, to, class, leaver.reason)).or_default();
            moved.0 += 1;
            moved.1 += leaver.size;
            gone += 1;
        }
    }

    for ((from, to, class, reason), (households, people)) in moves {
        log.write(ActionMessage { building: from, action: Action::Left { to, moved: Moved { class, reason, households, people } } });
        if let Ok((.., mut migration)) = towns.get_mut(from) {
            migration.today.push(MigrationMove { town: to, class, reason, arrived: false, households, people });
        }
    }
}
