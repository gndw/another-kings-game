//! The systems and their schedules. `Simulation::tick` runs the tick schedule (one game day), whose
//! `advancing_date` moves the date on and runs [`OnDay`] for the new day; then
//! `recording_actions` records the tick's `ActionMessage`s in the `ActionLog`, and `recording_history` adds
//! the day to each building's `BuildingHistory`.

use bevy_ecs::schedule::ScheduleLabel;

mod advancing_date;
mod buildings;
mod helper;
mod households;
mod recording_actions;
mod recording_history;

pub use advancing_date::*;
pub use buildings::*;
pub use helper::*;
pub use households::*;
pub use recording_actions::*;
pub use recording_history::*;

/// The schedule run every day, after the date has moved on. Add daily systems to it in
/// `Simulation::new`. It runs `sowing_fields`, `feeding_households`, `opening_extra_jobs`, `staffing_buildings`, `measuring_efficiency`, `renewing_logistics`, `rotting_stockpiles`, `stocking_markets`, `feeding_buildings`, `supplying_sites`,
/// `consuming_resources`, `producing_resources`, `raising_buildings`, `driving_convoys`, `assessing_demands`, `stewarding_trade`,
/// `listing_offers`, `trading_kingdoms`, `trading_port`, `collecting_production`, `paying_wages` and `shopping_households`, in that order.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
pub struct OnDay;
