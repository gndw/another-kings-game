use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::resources::{Calendar, GameClock, GameDate};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClockView {
    pub year: i32,
    pub month: u32,
    pub month_name: String,
    pub day: u32,
    pub speed: u32,
    pub paused: bool,
    pub speeds: Vec<u32>,
}

impl ClockView {
    pub fn from_world(world: &World) -> Self {
        let date = world.resource::<GameDate>();
        let clock = world.resource::<GameClock>();
        let calendar = world.resource::<Calendar>();
        ClockView {
            year: date.year,
            month: date.month,
            month_name: calendar.month(date.month).map(|m| m.name.clone()).unwrap_or_default(),
            day: date.day,
            speed: clock.speed,
            paused: clock.paused,
            speeds: calendar.speeds.clone(),
        }
    }
}
