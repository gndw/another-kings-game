//! The systems and their schedules. `Simulation::tick` runs the tick schedule (one game day), whose
//! `advancing_date` moves the date on and, on the first day of a month, runs [`OnMonth`].

use bevy_ecs::schedule::ScheduleLabel;

mod advancing_date;
mod producing_resources;

pub use advancing_date::*;
pub use producing_resources::*;

/// The schedule run on the first day of each month, after the date has moved on. Add monthly
/// systems to it in `Simulation::new`.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
pub struct OnMonth;
