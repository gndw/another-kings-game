use bevy_ecs::prelude::*;
use serde::Deserialize;

/// Today's date in the game, on the [`Calendar`](super::Calendar). Moved on each tick by
/// `systems::advancing_date`.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub struct GameDate {
    pub year: i32,
    /// From 1 to the number of months in the calendar.
    pub month: u32,
    /// From 1 to the length of the month.
    pub day: u32,
}

impl GameDate {
    /// Its place in the year, whatever the year.
    pub fn year_day(&self) -> YearDay {
        YearDay { month: self.month, day: self.day }
    }
}

/// A date that comes round every year, such as a harvest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct YearDay {
    pub month: u32,
    pub day: u32,
}
