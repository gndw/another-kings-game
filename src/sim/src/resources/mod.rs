//! Bevy resources: world-wide state, one of each per world. For now game time: the calendar from `calendar.ron` (`Calendar`),
//! today's date (`GameDate`) and how fast time runs (`GameClock`); the `Coinage`, what every coin is worth; the `Routes` between settlements; and the `ActionLog`, a record
//! of everything that has happened. The simulation advances one day
//! per tick (`Simulation::tick`); the shell decides when to tick, from the clock's speed.

mod actionlog;
mod calendar;
mod clock;
mod coinage;
mod date;
mod routes;

pub use actionlog::*;
pub use calendar::*;
pub use clock::*;
pub use coinage::*;
pub use date::*;
pub use routes::*;
