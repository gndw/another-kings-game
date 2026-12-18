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

#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
pub struct OnDay;
