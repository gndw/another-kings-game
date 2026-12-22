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
    for message in messages.drain() {
        let town = owners.get(message.building).map_or(message.building, |o| o.0);
        let Ok((located_in, kingdom)) = settlements.get(town) else { continue };

        log.push(ActionLogEntry {
            date: *date,
            land: located_in.0,
            kingdom: kingdom.map(|k| k.0),
            settlement: town,
            building: message.building,
            action: message.action,
        });
    }
}
