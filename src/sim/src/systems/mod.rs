//! The systems and their schedules. `Simulation::tick` runs the tick schedule (one game day), whose
//! `advancing_date` moves the date on and, on the first day of a month, runs [`OnMonth`].
//! Observers live here too: `administering_production` reacts to `BuildingProduced`.

use bevy_ecs::schedule::ScheduleLabel;

mod administering_production;
mod advancing_date;
mod consuming_resources;
mod feeding_buildings;
mod producing_resources;

pub use administering_production::*;
pub use advancing_date::*;
pub use consuming_resources::*;
pub use feeding_buildings::*;
pub use producing_resources::*;

/// The schedule run on the first day of each month, after the date has moved on. Add monthly
/// systems to it in `Simulation::new`. It runs `feeding_buildings`, `consuming_resources` and
/// `producing_resources`, in that order.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
pub struct OnMonth;
