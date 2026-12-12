use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::ActionMessage;
use crate::resources::{ActionLog, ActionLogEntry, GameDate};

pub fn recording_actions(
    mut messages: ResMut<Messages<ActionMessage>>,
    date: Res<GameDate>,
    owners: Query<&BuildingSettlement>,
    settlements: Query<(&SettlementLocatedIn, Option<&SettlementKingdom>)>,
    mut log: ResMut<ActionLog>,
) {
    // Take every message written this tick, the daily systems' and observers' included.
    for message in messages.drain() {
        // Find the settlement of the building it is about, and its land and kingdom.
        let Ok(owner) = owners.get(message.building) else { continue };
        let Ok((located_in, kingdom)) = settlements.get(owner.0) else { continue };

        // Record it under today's date.
        log.push(ActionLogEntry {
            date: *date,
            land: located_in.0,
            kingdom: kingdom.map(|k| k.0),
            settlement: owner.0,
            building: message.building,
            action: message.action,
        });
    }
}
