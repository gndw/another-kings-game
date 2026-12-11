use bevy_ecs::prelude::*;
use serde::Deserialize;

/// The months of the year and the speeds time can run at, from `calendar.ron`. No leap years.
#[derive(Resource, Debug, Clone)]
pub struct Calendar {
    /// In order; never empty.
    pub months: Vec<CalendarMonth>,
    /// Days per second, slowest first; never empty.
    pub speeds: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CalendarMonth {
    pub name: String,
    /// Above 0.
    pub days: u32,
}

impl Calendar {
    /// Month `month`, counting from 1.
    pub fn month(&self, month: u32) -> Option<&CalendarMonth> {
        self.months.get((month as usize).checked_sub(1)?)
    }
}
