//! The systems and their schedules. `Simulation::tick` runs the tick schedule (one game day), whose
//! `advancing_date` moves the date on and runs [`OnDay`] for the new day; then
//! `recording_actions` records the tick's `ActionMessage`s in the `ActionLog`, and `recording_history` adds
//! the day to each building's `BuildingHistory`.

use bevy_ecs::schedule::ScheduleLabel;

mod advancing_date;
mod assessing_demands;
mod carters;
mod collecting_production;
mod consuming_resources;
mod driving_convoys;
mod feeding_buildings;
mod feeding_households;
mod kingdom_stores;
mod kingdom_treasuries;
mod listing_offers;
mod measuring_efficiency;
mod opening_extra_jobs;
mod paying_wages;
mod producing_resources;
mod recording_actions;
mod recording_history;
mod renewing_logistics;
mod rotting_stockpiles;
mod shopping_households;
mod sowing_fields;
mod staffing_buildings;
mod stewarding_trade;
mod stocking_markets;
mod trading_kingdoms;
mod trading_port;

pub use advancing_date::*;
pub use assessing_demands::*;
pub use carters::*;
pub use collecting_production::*;
pub use consuming_resources::*;
pub use driving_convoys::*;
pub use feeding_buildings::*;
pub use feeding_households::*;
pub use kingdom_stores::*;
pub use kingdom_treasuries::*;
pub use listing_offers::*;
pub use measuring_efficiency::*;
pub use opening_extra_jobs::*;
pub use paying_wages::*;
pub use producing_resources::*;
pub use recording_actions::*;
pub use recording_history::*;
pub use renewing_logistics::*;
pub use rotting_stockpiles::*;
pub use shopping_households::*;
pub use sowing_fields::*;
pub use staffing_buildings::*;
pub use stewarding_trade::*;
pub use stocking_markets::*;
pub use trading_kingdoms::*;
pub use trading_port::*;

/// The schedule run every day, after the date has moved on. Add daily systems to it in
/// `Simulation::new`. It runs `sowing_fields`, `feeding_households`, `opening_extra_jobs`, `staffing_buildings`, `measuring_efficiency`, `renewing_logistics`, `rotting_stockpiles`, `stocking_markets`, `feeding_buildings`,
/// `consuming_resources`, `producing_resources`, `driving_convoys`, `assessing_demands`, `stewarding_trade`,
/// `listing_offers`, `trading_kingdoms`, `trading_port`, `collecting_production`, `paying_wages` and `shopping_households`, in that order.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
pub struct OnDay;
