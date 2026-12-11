use std::collections::VecDeque;

use bevy_ecs::prelude::*;

use super::GameDate;
use crate::messages::Action;

/// Everything that has happened, oldest first: one entry per [`ActionMessage`](crate::messages::ActionMessage),
/// with when and where. Filled by `systems::recording_actions` at the end of each tick. Keeps
/// the last [`ActionLog::LIMIT`] entries.
#[derive(Resource, Debug, Default)]
pub struct ActionLog {
    entries: VecDeque<ActionLogEntry>,
}

#[derive(Debug, Clone)]
pub struct ActionLogEntry {
    pub date: GameDate,
    /// The land the settlement stands on.
    pub land: Entity,
    /// The kingdom holding the settlement, if any.
    pub kingdom: Option<Entity>,
    pub settlement: Entity,
    /// The building it happened to.
    pub building: Entity,
    pub action: Action,
}

impl ActionLog {
    /// How many entries it keeps; older ones are dropped.
    pub const LIMIT: usize = 60_000;

    pub fn push(&mut self, entry: ActionLogEntry) {
        if self.entries.len() == Self::LIMIT {
            self.entries.pop_front();
        }
        self.entries.push_back(entry);
    }

    /// Oldest first.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &ActionLogEntry> {
        self.entries.iter()
    }
}
