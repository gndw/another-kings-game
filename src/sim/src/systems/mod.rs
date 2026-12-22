use bevy_ecs::schedule::ScheduleLabel;

mod advancing_date;
mod buildings;
mod helper;
mod households;
mod recording_actions;
mod recording_agreements;
mod recording_history;
mod recording_migration;
mod recording_trades;

pub use advancing_date::*;
pub use buildings::*;
pub use helper::*;
pub use households::*;
pub use recording_actions::*;
pub use recording_agreements::*;
pub use recording_history::*;
pub use recording_migration::*;
pub use recording_trades::*;

#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
pub struct OnDay;
