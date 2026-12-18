use bevy_ecs::prelude::*;

use crate::components::*;
use crate::resources::Calendar;

pub fn recording_trades(calendar: Res<Calendar>, mut towns: Query<&mut SettlementTrades>) {
    let limit = calendar.year_days() as usize;
    for mut trades in &mut towns {
        let today = std::mem::take(&mut trades.today);
        trades.days.push_back(today);
        while trades.days.len() > limit {
            trades.days.pop_front();
        }
    }
}
