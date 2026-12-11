//! The date and the time controls, for the clock bar (`get_clock`, and the `clock` event the
//! shell sends after each tick).

use bevy_ecs::prelude::*;
use serde::Serialize;

use crate::resources::{Calendar, GameClock, GameDate};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClockView {
    pub year: i32,
    /// From 1, in the calendar's order.
    pub month: u32,
    pub month_name: String,
    pub day: u32,
    /// Days per second; one of `speeds`.
    pub speed: u32,
    pub paused: bool,
    /// The speeds the player can pick, slowest first.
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
