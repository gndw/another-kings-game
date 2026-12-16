use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::Action;
use crate::resources::{ActionLog, Calendar, GameDate};

pub fn recording_history(
    date: Res<GameDate>,
    calendar: Res<Calendar>,
    log: Res<ActionLog>,
    mut buildings: Query<(
        Entity,
        Option<&BuildingEfficiency>,
        Option<&BuildingLogistics>,
        Option<&BuildingStockpile>,
        &mut BuildingHistory,
    )>,
) {
    // Add up what each building did today, from today's entries in the action log.
    let mut days: BTreeMap<Entity, BuildingDay> = BTreeMap::new();
    for entry in log.iter().rev().take_while(|e| e.date == *date) {
        let day = days.entry(entry.building).or_default();
        match &entry.action {
            Action::Produced(goods) => add(&mut day.produced, goods),
            Action::Consumed(goods) => add(&mut day.consumed, goods),
            Action::Rotted(goods) => add(&mut day.rotted, goods),
            Action::Retailed { goods, money } | Action::Shipped { goods, money } => {
                add(&mut day.sold, goods);
                day.earned += money;
            }
            Action::Exported { goods, .. } => add(&mut day.exported, goods),
            Action::Imported { goods, .. } => add(&mut day.imported, goods),
            _ => {}
        }
    }

    for (building, efficiency, logistics, stockpile, mut history) in &mut buildings {
        let mut day = days.remove(&building).unwrap_or_default();

        // How much it handled out of how much it could.
        if let Some(logistics) = logistics {
            day.moved = *logistics;
        }

        // How its stock changed since yesterday.
        if let Some(stockpile) = stockpile {
            for &r in stockpile.0.keys().chain(history.held.keys()) {
                let change = stockpile.get(r) as i64 - history.held.get(&r).copied().unwrap_or(0) as i64;
                if change != 0 {
                    day.stock_change.insert(r, change);
                }
            }
            history.held = stockpile.0.clone();
        }

        // How well it worked. Keep a year of days.
        day.efficiency = efficiency.map(|e| e.0);
        history.push(day, calendar.year_days() as usize);
    }
}

fn add(to: &mut BTreeMap<Entity, u32>, goods: &[ResourceAmount]) {
    for a in goods {
        *to.entry(a.resource).or_default() += a.amount;
    }
}
