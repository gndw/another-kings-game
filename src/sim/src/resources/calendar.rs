use bevy_ecs::prelude::*;
use serde::Deserialize;

use super::YearDay;

#[derive(Resource, Debug, Clone)]
pub struct Calendar {
    pub months: Vec<CalendarMonth>,
    pub speeds: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CalendarMonth {
    pub name: String,
    pub days: u32,
}

impl Calendar {
    pub fn month(&self, month: u32) -> Option<&CalendarMonth> {
        self.months.get((month as usize).checked_sub(1)?)
    }

    pub fn has(&self, date: YearDay) -> bool {
        self.month(date.month).is_some_and(|m| (1..=m.days).contains(&date.day))
    }

    pub fn year_days(&self) -> u32 {
        self.months.iter().map(|m| m.days).sum()
    }

    pub fn days_until(&self, from: YearDay, to: YearDay) -> u32 {
        let year = self.year_days();
        let place = |d: YearDay| self.months.iter().take(d.month as usize - 1).map(|m| m.days).sum::<u32>() + d.day;
        match (place(to) + year - place(from)) % year {
            0 => year,
            days => days,
        }
    }
}
