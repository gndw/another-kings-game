use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::Action;
use crate::resources::{ActionLog, Calendar, GameDate};

pub fn recording_history(
    date: Res<GameDate>,
    calendar: Res<Calendar>,
    log: Res<ActionLog>,
    port_kinds: Query<&BuildingKindPort>,
    mut buildings: Query<(
        Entity,
        &BuildingOfKind,
        &BuildingCount,
        &BuildingStaff,
        Option<&BuildingEfficiency>,
        Option<&BuildingLogistics>,
        Option<&BuildingStockpile>,
        Option<&mut BuildingDeliveries>,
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
            Action::Retailed { goods, money } | Action::Sold { goods, money, .. } => {
                add(&mut day.sold, goods);
                day.earned += money;
            }
            Action::Bought { goods, money, .. } => {
                add(&mut day.bought, goods);
                day.spent += money;
            }
            _ => {}
        }

        // Goods a port ships overseas, in or out. Those it buys from other kingdoms count once, when
        // they are sold.
        if let Action::Sold { to: None, goods, .. } | Action::Bought { from: None, goods, .. } = &entry.action {
            day.moved.used += goods.iter().map(|a| a.amount).sum::<u32>();
        }
    }

    for (building, of_kind, count, staff, efficiency, logistics, stockpile, deliveries, mut history) in &mut buildings {
        let mut day = days.remove(&building).unwrap_or_default();

        // How many goods it handled out of how many it could, or a port's cargo.
        if let Some(logistics) = logistics {
            day.moved = *logistics;
        } else if let Ok(port) = port_kinds.get(of_kind.0) {
            day.moved.capacity = port.cargo(count.0, staff.share() * efficiency.map_or(1.0, |e| e.0));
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

        // What its town received and sent today; tomorrow starts from nothing.
        if let Some(mut deliveries) = deliveries {
            day.deliveries = std::mem::take(&mut *deliveries);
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
