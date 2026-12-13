//! Records a state's `histories.ron` again: what each building did in the last of `YEARS` years simulated from
//! that state. Run it with `make history` (`STATE=<name>` for another state than the default) after changing
//! the economy, the state or the start date. The comment at the top of the file is kept.
//!
//! record_history <def folder> <state folder>

use std::collections::BTreeMap;
use std::path::Path;

use bevy_ecs::prelude::*;
use sim::components::*;
use sim::resources::Coinage;
use sim::{Calendar, DataDef, GameDate, Simulation, StateFiles};

/// Years to simulate: by the last, what the state starts with no longer makes much difference.
const YEARS: u32 = 3;

fn main() {
    if let Err(problem) = record() {
        eprintln!("{problem}");
        std::process::exit(1);
    }
}

fn record() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let [_, def, state] = args.as_slice() else { return Err("usage: record_history <def folder> <state folder>".into()) };

    // Start without the old history: it may name buildings the state no longer has.
    let mut files = StateFiles::read(state)?;
    let old = std::mem::replace(&mut files.histories, "[]".to_string());
    let data = DataDef::load_files(def, &files)?;
    let mut sim = Simulation::new(&data);

    // Simulate, noting the dates of the last year. They are written as if it came before the start.
    let start = *sim.world().resource::<GameDate>();
    let year_days = sim.world().resource::<Calendar>().year_days();
    let mut dates = Vec::new();
    for day in 0..year_days * YEARS {
        sim.tick();
        if day >= year_days * (YEARS - 1) {
            dates.push(*sim.world().resource::<GameDate>());
        }
    }
    let world = sim.world();
    let calendar = world.resource::<Calendar>();
    let coinage = world.resource::<Coinage>();
    let years_back = dates.last().map_or(0, |d| d.year - start.year);

    // Goods and coins are listed in the order of their files.
    let order: Vec<&str> = data.currencies.iter().map(|c| c.id.as_str()).chain(data.resources.iter().map(|r| r.id.as_str())).collect();
    let list = |mut amounts: Vec<(&str, String)>| {
        amounts.sort_by_key(|(id, _)| order.iter().position(|o| o == id));
        format!("{{ {} }}", amounts.iter().map(|(id, n)| format!("\"{id}\": {n}")).collect::<Vec<_>>().join(", "))
    };
    let resource = |r: Entity| world.get::<ResourceId>(r).map_or("", |id| id.0.as_str());
    let goods = |of: &BTreeMap<Entity, u32>| list(of.iter().map(|(&r, n)| (resource(r), n.to_string())).collect());
    let money = |sum: u64| {
        let coins = coinage.coins(sum);
        list(coins.iter().filter(|(_, n)| **n > 0).map(|(&c, n)| (world.get::<CurrencyId>(c).map_or("", |id| id.0.as_str()), n.to_string())).collect())
    };

    // What each building did, by its settlement and kind.
    let mut settlements = world.try_query::<(&SettlementId, &SettlementBuildings)>().ok_or("the state has no settlements")?;
    let mut histories: BTreeMap<(&str, &str), &BuildingHistory> = BTreeMap::new();
    for (settlement, buildings) in settlements.iter(world) {
        for building in buildings.iter() {
            let kind = world.get::<BuildingOfKind>(building).and_then(|k| world.get::<BuildingKindId>(k.0));
            if let (Some(kind), Some(history)) = (kind, world.get::<BuildingHistory>(building)) {
                histories.insert((&settlement.0, &kind.0), history);
            }
        }
    }

    // Keep the comment above the list, then write one entry for each building, in the order of
    // `settlements.ron`.
    let mut out: String = old.lines().take_while(|l| !l.starts_with('[')).map(|l| format!("{l}\n")).collect();
    out += "[\n";
    for settlement in &data.settlements {
        for building in &settlement.buildings {
            let Some(history) = histories.get(&(settlement.id.as_str(), building.kind.as_str())) else { continue };
            out += &format!("    (\n        settlement: \"{}\",\n        building: \"{}\",\n        days: [\n", settlement.id, building.kind);
            for (i, (day, date)) in history.days.iter().zip(&dates).enumerate() {
                if i == 0 || date.day == 1 {
                    let month = calendar.month(date.month).map_or("", |m| m.name.as_str());
                    out += &format!("            // {month} {}\n", date.year - years_back);
                }

                // Only what it did that day.
                let mut fields = Vec::new();
                if let Some(efficiency) = day.efficiency {
                    fields.push(format!("efficiency: {}", (efficiency * 1000.0).round() / 1000.0));
                }
                let mut add = |name: &str, of: &BTreeMap<Entity, u32>| {
                    if !of.is_empty() {
                        fields.push(format!("{name}: {}", goods(of)));
                    }
                };
                add("produced", &day.produced);
                add("consumed", &day.consumed);
                add("rotted", &day.rotted);
                add("sold", &day.sold);
                if day.earned > 0 {
                    fields.push(format!("earned: {}", money(day.earned)));
                }
                if !day.bought.is_empty() {
                    fields.push(format!("bought: {}", goods(&day.bought)));
                }
                if day.spent > 0 {
                    fields.push(format!("spent: {}", money(day.spent)));
                }
                if day.moved.capacity > 0 || day.moved.used > 0 {
                    fields.push(format!("moved: ({}, {})", day.moved.used, day.moved.capacity));
                }
                if !day.stock_change.is_empty() {
                    fields.push(format!("stock_change: {}", list(day.stock_change.iter().map(|(&r, n)| (resource(r), n.to_string())).collect())));
                }
                let deliveries = &day.deliveries;
                for (name, of) in [
                    ("from_kingdom", &deliveries.kingdom),
                    ("from_abroad", &deliveries.abroad),
                    ("from_overseas", &deliveries.overseas),
                    ("sent", &deliveries.sent),
                ] {
                    if !of.is_empty() {
                        fields.push(format!("{name}: {}", goods(of)));
                    }
                }
                out += &format!("            ({}),\n", fields.join(", "));
            }
            out += "        ],\n    ),\n";
        }
    }
    out += "]\n";

    // Check that the game can load it before replacing the old one.
    files.histories = out;
    DataDef::load_files(def, &files)?;
    let path = Path::new(state).join("histories.ron");
    std::fs::write(&path, &files.histories)?;
    println!("{} {}", if files.histories == old { "No change in" } else { "Recorded" }, path.display());
    Ok(())
}
