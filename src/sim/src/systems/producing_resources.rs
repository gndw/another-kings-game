use bevy_ecs::prelude::*;

use crate::components::*;
use crate::events::BuildingProduced;
use crate::messages::{Action, ActionMessage};
use crate::resources::{Calendar, GameDate};

pub fn producing_resources(
    mut commands: Commands,
    date: Res<GameDate>,
    calendar: Res<Calendar>,
    mut log: MessageWriter<ActionMessage>,
    settlements: Query<&SettlementFed>,
    mut buildings: Query<(
        Entity,
        &BuildingOfKind,
        &BuildingSettlement,
        &BuildingCount,
        &BuildingStaff,
        &BuildingStatus,
        Option<&mut BuildingCycle>,
        Option<&mut BuildingCrop>,
        &mut BuildingInternalStorage,
    )>,
    kinds: Query<(
        &BuildingKindProduces,
        &BuildingKindInternalStorage,
        Option<&BuildingKindSeason>,
    )>,
) {
    for (building, of_kind, settlement, count, staff, status, cycle, crop, mut storage) in &mut buildings {
        let Ok((produces, kind_storage, season)) = kinds.get(of_kind.0) else { continue };

        // Today's work: the share of its workers it has, as well as they are fed.
        let work = match status {
            BuildingStatus::Active => staff.share() * settlements.get(settlement.0).map_or(1.0, |fed| fed.0),
            BuildingStatus::Inactive => 0.0,
        };

        // What is ready today: how many of the buildings bring in their output, and the share of it
        // they yield, which is the share of the full work that was done.
        let mut ready = None;

        // All year round, the buildings take turns: each day those whose turn it is finish a batch.
        if let Some(mut cycle) = cycle {
            cycle.advance(work);
            ready = Some((cycle.due(count.0, 0), cycle.share(0)));
        }

        // A crop grows until its harvest date, when all of them bring it in at once and then rest
        // until they sow again.
        if let (Some(mut crop), Some(season)) = (crop, season) {
            if season.harvest == date.year_day() {
                let full = calendar.days_until(season.sow, season.harvest) as f32;
                ready = crop.0.take().map(|worked| (count.0, worked / full));
            } else if let Some(worked) = &mut crop.0 {
                *worked += work;
            }
        }

        // Put the output into the internal storage (what doesn't fit is lost) and log it.
        if let Some((buildings, share)) = ready {
            let made: Vec<(Entity, u32)> = produces
                .0
                .iter()
                .map(|a| {
                    let amount = scale(a.amount * buildings, share.min(1.0));
                    (a.resource, storage.put(a.resource, amount, kind_storage.capacity(a.resource, count.0)))
                })
                .collect();
            log.write_batch(ActionMessage::of(building, made, Action::Produced));
        }

        // While it holds any of its output, ask the town administration (`administering_production`)
        // every day to collect it.
        let goods: Vec<ResourceAmount> = produces
            .0
            .iter()
            .map(|a| ResourceAmount { resource: a.resource, amount: storage.get(a.resource) })
            .filter(|a| a.amount > 0)
            .collect();
        if !goods.is_empty() {
            commands.trigger(BuildingProduced { entity: building, goods });
        }
    }
}
