use bevy_ecs::prelude::*;

use crate::resources::{Calendar, GameDate};

/// Moves the date on by one day.
pub fn advance_date(calendar: Res<Calendar>, mut date: ResMut<GameDate>) {
    *date = next_date(*date, &calendar);
}

/// The day after `date`, on `calendar`: the next day of the month, else the first of the next
/// month, else the first of the next year.
fn next_date(date: GameDate, calendar: &Calendar) -> GameDate {
    let days = calendar.month(date.month).map_or(0, |m| m.days);
    if date.day < days {
        GameDate { day: date.day + 1, ..date }
    } else if (date.month as usize) < calendar.months.len() {
        GameDate { month: date.month + 1, day: 1, ..date }
    } else {
        GameDate { year: date.year + 1, month: 1, day: 1 }
    }
}
