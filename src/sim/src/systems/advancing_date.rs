use bevy_ecs::prelude::*;

use super::OnMonth;
use crate::resources::{Calendar, GameDate};

/// Runs once per tick: moves the date on by one day, on the calendar (the next day of the month,
/// else the first of the next month, else the first of the next year). When that is the first day
/// of a month, it then runs the [`OnMonth`] schedule.
///
/// An exclusive system (it takes the whole world), so it can run another schedule.
pub fn advancing_date(world: &mut World) {
    let date = *world.resource::<GameDate>();
    let calendar = world.resource::<Calendar>();
    let days = calendar.month(date.month).map_or(0, |m| m.days);
    let next = if date.day < days {
        GameDate { day: date.day + 1, ..date }
    } else if (date.month as usize) < calendar.months.len() {
        GameDate { month: date.month + 1, day: 1, ..date }
    } else {
        GameDate { year: date.year + 1, month: 1, day: 1 }
    };
    *world.resource_mut::<GameDate>() = next;

    if next.day == 1 {
        world.run_schedule(OnMonth);
    }
}
