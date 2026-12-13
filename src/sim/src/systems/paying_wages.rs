use bevy_ecs::prelude::*;

use super::KingdomTreasuries;
use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::{Coinage, GameDate};

pub fn paying_wages(
    coinage: Res<Coinage>,
    date: Res<GameDate>,
    settlements: Query<(Entity, &SettlementBuildings, &SettlementHouseholds)>,
    buildings: Query<(&BuildingOfKind, &BuildingStatus)>,
    administrations: Query<(), With<BuildingKindAdministration>>,
    kinds: Query<&BuildingKindWorkers>,
    mut households: Query<(&HouseholdClass, &HouseholdJob, &mut HouseholdCoins)>,
    mut treasuries: KingdomTreasuries,
    mut log: MessageWriter<ActionMessage>,
) {
    for (settlement, settlement_buildings, settlement_households) in &settlements {
        // The town administration hands out the wages; without workers in it, nobody is paid today.
        let administration = settlement_buildings.iter().find(|&b| {
            buildings.get(b).is_ok_and(|(kind, status)| administrations.contains(kind.0) && *status == BuildingStatus::Active)
        });
        let Some(administration) = administration else { continue };

        // They come out of the kingdom's treasury.
        let Some(mut treasury) = treasuries.of(settlement) else { continue };

        // Everyone with a job is paid, also on a farm that rests between harvest and sowing. Start from
        // another household each day, so when money is short it isn't always the same ones who miss out.
        let workers: Vec<Entity> = settlement_households.iter().filter(|&h| households.contains(h)).collect();
        let start = date.day as usize % workers.len().max(1);
        let mut paid = 0;
        for &worker in workers[start..].iter().chain(&workers[..start]) {
            let Ok((class, job, mut purse)) = households.get_mut(worker) else { continue };

            // The wage is the one its building pays its class: all of it, or nothing if the treasury
            // can't.
            let wage = buildings.get(job.0).ok().and_then(|(kind, _)| kinds.get(kind.0).ok()).map_or(0, |w| w.wage(class.0));
            let Some(coins) = coinage.pay(&mut treasury.0, wage) else { continue };
            coinage.put(&mut purse.0, coins);
            paid += wage;
        }

        // Log the whole town's wages as one entry.
        if paid > 0 {
            log.write(ActionMessage { building: administration, action: Action::Paid { money: paid } });
        }
    }
}
