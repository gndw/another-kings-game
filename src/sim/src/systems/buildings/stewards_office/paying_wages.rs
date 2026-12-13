use bevy_ecs::prelude::*;

use crate::systems::basket_cost;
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
    prices: Query<&ResourcePrice>,
    reliefs: Query<&PopulationRelief>,
    lifestyles: Query<&LifestyleNeeds>,
    mut households: Query<(&HouseholdClass, &HouseholdSize, Option<&HouseholdJob>, &mut HouseholdCoins)>,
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
        let everyone: Vec<Entity> = towns
            .settlements()
            .iter()
            .filter_map(|&s| settlements.get(s).ok())
            .flat_map(|h| h.iter())
            .collect();
        let (workers, jobless): (Vec<Entity>, Vec<Entity>) =
            everyone.into_iter().partition(|&h| households.get(h).is_ok_and(|(_, _, job, _)| job.is_some()));
        let start = date.day as usize * 997 % workers.len().max(1);
        let mut paid = 0;
        for &worker in workers[start..].iter().chain(&workers[..start]) {
            let Ok((class, _, Some(job), mut purse)) = households.get_mut(worker) else { continue };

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

        // With what is left, those without a job get enough to buy a day of their class's relief lifestyle.
        let mut given = 0;
        for household in jobless {
            let Ok((class, size, _, mut purse)) = households.get_mut(household) else { continue };
            let Some(needs) = reliefs.get(class.0).ok().and_then(|r| lifestyles.get(r.0).ok()) else { continue };
            let relief = basket_cost(needs.of(size.0).iter().map(|a| (a.resource, a.amount)), &prices);
            let Some(coins) = coinage.pay(&mut treasury.0, relief) else { continue };
            coinage.put(&mut purse.0, coins);
            given += relief;
        }
        if given > 0 {
            log.write(ActionMessage { building: office, action: Action::Relieved { money: given } });
        }
    }
}
