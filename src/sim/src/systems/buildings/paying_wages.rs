use bevy_ecs::prelude::*;

use crate::components::*;
use crate::systems::{KingdomTreasuries, Wages};
use crate::messages::{Action, ActionMessage};
use crate::resources::{Coinage, GameDate};

pub fn paying_wages(
    coinage: Res<Coinage>,
    date: Res<GameDate>,
    buildings: Query<(Entity, &BuildingSettlement)>,
    workers: Query<&BuildingHouseholds>,
    wages: Wages,
    mut treasuries: KingdomTreasuries,
    mut households: Query<(&HouseholdClass, &mut HouseholdCoins)>,
    mut log: MessageWriter<ActionMessage>,
) {
    // Start from another building every day, so when money is short it isn't always the same ones who miss out.
    let payers: Vec<(Entity, Entity)> = buildings.iter().map(|(b, located)| (b, located.0)).collect();
    let start = date.day as usize * 997 % payers.len().max(1);

    for &(building, settlement) in payers[start..].iter().chain(&payers[..start]) {
        // The money comes from the treasury of its kingdom. Where no kingdom rules, nobody is paid.
        let Some(mut treasury) = treasuries.of(settlement) else { continue };

        // It pays everyone who works there, also when it is turned off or rests between harvest and sowing.
        // Start far from yesterday's first household too.
        let staff: Vec<Entity> = workers.get(building).into_iter().flat_map(|w| w.iter()).collect();
        let first = date.day as usize * 997 % staff.len().max(1);
        let mut paid = 0;
        for &worker in staff[first..].iter().chain(&staff[..first]) {
            let Ok((class, mut purse)) = households.get_mut(worker) else { continue };

            // The wage its class gets there: all of it, or nothing if the treasury can't.
            let wage = wages.of(building, class.0);
            let Some(coins) = coinage.pay(&mut treasury.0, wage) else { continue };
            coinage.put(&mut purse.0, coins);
            paid += wage;
        }

        // Log the building's wages as one entry.
        if paid > 0 {
            log.write(ActionMessage { building, action: Action::Paid { money: paid } });
        }
    }
}
