use bevy_ecs::prelude::*;

use super::OnDay;
use crate::resources::{Calendar, GameDate};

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
    world.run_schedule(OnDay);
}
