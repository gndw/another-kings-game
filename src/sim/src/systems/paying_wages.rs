use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::{Coinage, GameDate};

pub fn paying_wages(
    coinage: Res<Coinage>,
    date: Res<GameDate>,
    mut offices: Query<(Entity, &BuildingStaff, &BuildingSettlement, &mut BuildingTreasury)>,
    capitals: Query<&SettlementCapitalOf>,
    kingdoms: Query<&KingdomSettlements>,
    settlements: Query<&SettlementHouseholds>,
    buildings: Query<&BuildingOfKind>,
    kinds: Query<&BuildingKindWorkers>,
    mut households: Query<(&HouseholdClass, &HouseholdJob, &mut HouseholdCoins)>,
    mut log: MessageWriter<ActionMessage>,
) {
    for (office, staff, located, mut treasury) in &mut offices {
        // The steward pays the workers of every town of the kingdom. Without workers in the steward's
        // office, nobody is paid today.
        let Ok(capital_of) = capitals.get(located.0) else { continue };
        let Ok(towns) = kingdoms.get(capital_of.get()) else { continue };
        if staff.share() == 0.0 {
            continue;
        }

        // Everyone with a job is paid, also on a farm that rests between harvest and sowing. Start far from
        // yesterday's first household, so when money is short it isn't always the same ones who miss out.
        let workers: Vec<Entity> = towns
            .settlements()
            .iter()
            .filter_map(|&s| settlements.get(s).ok())
            .flat_map(|h| h.iter())
            .filter(|&h| households.contains(h))
            .collect();
        let start = date.day as usize * 997 % workers.len().max(1);
        let mut paid = 0;
        for &worker in workers[start..].iter().chain(&workers[..start]) {
            let Ok((class, job, mut purse)) = households.get_mut(worker) else { continue };

            // The wage is the one its building pays its class: all of it, or nothing if the treasury
            // can't.
            let wage = buildings.get(job.0).ok().and_then(|kind| kinds.get(kind.0).ok()).map_or(0, |w| w.wage(class.0));
            let Some(coins) = coinage.pay(&mut treasury.0, wage) else { continue };
            coinage.put(&mut purse.0, coins);
            paid += wage;
        }

        // Log the whole kingdom's wages as one entry.
        if paid > 0 {
            log.write(ActionMessage { building: office, action: Action::Paid { money: paid } });
        }
    }
}
