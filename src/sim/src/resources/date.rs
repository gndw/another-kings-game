use bevy_ecs::prelude::*;
use serde::Deserialize;

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub struct GameDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl GameDate {
    pub fn year_day(&self) -> YearDay {
        YearDay { month: self.month, day: self.day }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct YearDay {
    pub month: u32,
    pub day: u32,
}
