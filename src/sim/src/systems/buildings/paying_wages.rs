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
    let payers: Vec<(Entity, Entity)> = buildings.iter().map(|(b, located)| (b, located.0)).collect();
    let start = date.day as usize * 997 % payers.len().max(1);

    for &(building, settlement) in payers[start..].iter().chain(&payers[..start]) {
        let Some(mut treasury) = treasuries.of(settlement) else { continue };

        let staff: Vec<Entity> = workers.get(building).into_iter().flat_map(|w| w.iter()).collect();
        let first = date.day as usize * 997 % staff.len().max(1);
        let mut paid = 0;
        for &worker in staff[first..].iter().chain(&staff[..first]) {
            let Ok((class, mut purse)) = households.get_mut(worker) else { continue };

            let wage = wages.of(building, class.0);
            let Some(coins) = coinage.pay(&mut treasury.0, wage) else { continue };
            coinage.put(&mut purse.0, coins);
            paid += wage;
        }

        if paid > 0 {
            log.write(ActionMessage { building, action: Action::Paid { money: paid } });
        }
    }
}
