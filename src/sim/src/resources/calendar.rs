use bevy_ecs::prelude::*;
use serde::Deserialize;

use super::YearDay;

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

    /// Whether `date` is a day of this calendar.
    pub fn has(&self, date: YearDay) -> bool {
        self.month(date.month).is_some_and(|m| (1..=m.days).contains(&date.day))
    }

    /// How many days a year has.
    pub fn year_days(&self) -> u32 {
        self.months.iter().map(|m| m.days).sum()
    }

    /// Days from `from` to the next `to`: 1 for the day after, a whole year for the same day.
    pub fn days_until(&self, from: YearDay, to: YearDay) -> u32 {
        let year = self.year_days();
        let place = |d: YearDay| self.months.iter().take(d.month as usize - 1).map(|m| m.days).sum::<u32>() + d.day;
        match (place(to) + year - place(from)) % year {
            0 => year,
            days => days,
        }
    }
}
