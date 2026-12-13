use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::GameDate;

pub fn paying_households(
    date: Res<GameDate>,
    settlements: Query<(&SettlementBuildings, &SettlementHouseholds)>,
    buildings: Query<(&BuildingOfKind, &BuildingStatus)>,
    administrations: Query<(), With<BuildingKindAdministration>>,
    lifestyles: Query<&LifestyleNeeds>,
    mut households: Query<(&HouseholdLifestyle, &HouseholdSize, &mut HouseholdInventory), With<HouseholdJob>>,
    mut stockpiles: Query<&mut BuildingStockpile>,
    mut log: MessageWriter<ActionMessage>,
) {
    for (settlement_buildings, settlement_households) in &settlements {
        // The town administration hands out the pay; without workers in it, nobody is paid today.
        let administration = settlement_buildings.iter().find(|&b| {
            buildings.get(b).is_ok_and(|(kind, status)| administrations.contains(kind.0) && *status == BuildingStatus::Active)
        });
        let Some(administration) = administration else { continue };

        // Everyone with a job is paid, also on a farm that rests between harvest and sowing. Start from
        // another household each day, so when pay is short it isn't always the same ones who miss out.
        let workers: Vec<Entity> = settlement_households.iter().filter(|&h| households.contains(h)).collect();
        let start = date.day as usize % workers.len().max(1);
        let workers = workers[start..].iter().chain(&workers[..start]);

        // A day's pay is a day of what the household needs.
        let mut owed: BTreeMap<Entity, u32> = BTreeMap::new();
        for &worker in workers.clone() {
            let Ok((lifestyle, size, _)) = households.get(worker) else { continue };
            for need in lifestyles.get(lifestyle.0).map(|n| n.of(size.0)).unwrap_or_default() {
                *owed.entry(need.resource).or_default() += need.amount;
            }
        }

        // Take it from the storehouses in order, as far as they hold it.
        let mut paid = owed.clone();
        for (&r, paid) in &mut paid {
            let mut left = *paid;
            for store in settlement_buildings.iter() {
                if let Ok(mut stockpile) = stockpiles.get_mut(store) {
                    left -= stockpile.take(r, left);
                }
            }
            *paid -= left;
        }

        // Share it out by need. Each household gets its part of the running total, so the whole numbers
        // add up to exactly what was taken.
        let mut counted: BTreeMap<Entity, u32> = BTreeMap::new();
        for &worker in workers {
            let Ok((lifestyle, size, mut inventory)) = households.get_mut(worker) else { continue };
            for need in lifestyles.get(lifestyle.0).map(|n| n.of(size.0)).unwrap_or_default() {
                let part = |n: u32| (n as u64 * paid[&need.resource] as u64 / owed[&need.resource] as u64) as u32;
                let before = counted.entry(need.resource).or_default();
                inventory.put(need.resource, part(*before + need.amount) - part(*before));
                *before += need.amount;
            }
        }

        // Log the whole town's pay as one entry.
        log.write_batch(ActionMessage::of(administration, paid, Action::Paid));
    }
}
