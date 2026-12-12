use bevy_ecs::prelude::*;

use super::OnDay;
use crate::resources::{Calendar, GameDate};

pub fn advancing_date(world: &mut World) {
    // Read today's date and how many days its month has.
    let date = *world.resource::<GameDate>();
    let calendar = world.resource::<Calendar>();
    let days = calendar.month(date.month).map_or(0, |m| m.days);

    // The next day of the month, else the first of the next month, else of the next year.
    let next = if date.day < days {
        GameDate { day: date.day + 1, ..date }
    } else if (date.month as usize) < calendar.months.len() {
        GameDate { month: date.month + 1, day: 1, ..date }
    } else {
        GameDate { year: date.year + 1, month: 1, day: 1 }
    };

    // Set the new date, then run the daily systems for it. Running a schedule needs the whole
    // world, which is why this system is exclusive.
    *world.resource_mut::<GameDate>() = next;
    world.run_schedule(OnDay);
}
