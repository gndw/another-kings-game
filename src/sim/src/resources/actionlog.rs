use std::collections::VecDeque;

use bevy_ecs::prelude::*;

use super::GameDate;
use crate::messages::Action;

#[derive(Resource, Debug, Default)]
pub struct ActionLog {
    entries: VecDeque<ActionLogEntry>,
}

#[derive(Debug, Clone)]
pub struct ActionLogEntry {
    pub date: GameDate,
    pub land: Entity,
    pub kingdom: Option<Entity>,
    pub settlement: Entity,
    pub building: Entity,
    pub action: Action,
}

impl ActionLog {
    pub const LIMIT: usize = 60_000;

    pub fn push(&mut self, entry: ActionLogEntry) {
        if self.entries.len() == Self::LIMIT {
            self.entries.pop_front();
        }
        self.entries.push_back(entry);
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &ActionLogEntry> {
        self.entries.iter()
    }
}
