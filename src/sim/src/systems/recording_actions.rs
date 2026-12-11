use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::ActionMessage;
use crate::resources::{ActionLog, ActionLogEntry, GameDate};

/// The last system of each tick: reads every [`ActionMessage`] written during it (including
/// those from `OnMonth` and its observers) and records each in the [`ActionLog`], with today's
/// date and the building's settlement, land and kingdom.
pub fn recording_actions(
    mut messages: ResMut<Messages<ActionMessage>>,
    date: Res<GameDate>,
    owners: Query<&BuildingSettlement>,
    settlements: Query<(&SettlementLocatedIn, Option<&SettlementKingdom>)>,
    mut log: ResMut<ActionLog>,
) {
    for message in messages.drain() {
        let Ok(owner) = owners.get(message.building) else { continue };
        let Ok((located_in, kingdom)) = settlements.get(owner.0) else { continue };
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
