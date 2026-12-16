use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use sim::{ActionLogEntryView, BuildingStatsView, ClockView, DataDef, DataSources, KingdomRowView, LandRowView, MapView, SettlementRowView, Simulation, StateFiles, TradeView};
use tauri::{AppHandle, Emitter};

/// The definitions are embedded at compile time; edit `assets/def/*.ron` and rebuild.
const CALENDAR_RON: &str = include_str!("../../../assets/def/calendar.ron");
const GROUNDS_RON: &str = include_str!("../../../assets/def/grounds.ron");
const CURRENCIES_RON: &str = include_str!("../../../assets/def/currencies.ron");
const RESOURCES_RON: &str = include_str!("../../../assets/def/resources.ron");
const POPULATIONS_RON: &str = include_str!("../../../assets/def/populations.ron");
const BUILDINGS_RON: &str = include_str!("../../../assets/def/buildings.ron");
const MAP_RON: &str = include_str!("../../../assets/def/map.ron");
/// The state a game starts from unless `--state` says otherwise (`starting_state`), embedded too.
const START_RON: &str = include_str!("../../../assets/states/default/start.ron");
const SETTLEMENTS_RON: &str = include_str!("../../../assets/states/default/settlements.ron");
const HOUSEHOLDS_RON: &str = include_str!("../../../assets/states/default/households.ron");
const KINGDOMS_RON: &str = include_str!("../../../assets/states/default/kingdoms.ron");
const ROADS_RON: &str = include_str!("../../../assets/states/default/roads.ron");

struct GameState(Arc<Mutex<Simulation>>);

/// The event the clock loop sends after each batch of ticks, with a [`ClockView`].
const CLOCK_EVENT: &str = "clock";

/// How often the clock loop wakes to check whether a day has passed.
const CLOCK_STEP: Duration = Duration::from_millis(10);

#[tauri::command]
fn get_clock(state: tauri::State<'_, GameState>) -> ClockView {
    state.0.lock().expect("simulation lock poisoned").clock_view()
}

/// Set the speed in days per second (one of `ClockView.speeds`); other values are ignored.
#[tauri::command]
fn set_speed(state: tauri::State<'_, GameState>, speed: u32) -> ClockView {
    let mut sim = state.0.lock().expect("simulation lock poisoned");
    sim.set_speed(speed);
    sim.clock_view()
}

#[tauri::command]
fn toggle_pause(state: tauri::State<'_, GameState>) -> ClockView {
    let mut sim = state.0.lock().expect("simulation lock poisoned");
    sim.toggle_pause();
    sim.clock_view()
}

/// Runs game time against the wall clock: while unpaused, `speed` ticks (days) each second.
/// After ticking it sends the new date to the UI as a `clock` event.
fn run_clock(sim: Arc<Mutex<Simulation>>, app: AppHandle) {
    let mut last = Instant::now();
    // Days owed but not yet ticked; carries fractions of a day between wake-ups.
    let mut owed = 0.0_f64;
    loop {
        thread::sleep(CLOCK_STEP);
        let now = Instant::now();
        let elapsed = now - last;
        last = now;

        let view = {
            let mut sim = sim.lock().expect("simulation lock poisoned");
            let clock = sim.clock();
            if clock.paused {
                owed = 0.0;
                continue;
            }
            owed += elapsed.as_secs_f64() * clock.speed as f64;
            if owed < 1.0 {
                continue;
            }
            while owed >= 1.0 {
                sim.tick();
                owed -= 1.0;
            }
            sim.clock_view()
        };
        let _ = app.emit(CLOCK_EVENT, view);
    }
}

#[tauri::command]
fn get_map(state: tauri::State<'_, GameState>) -> MapView {
    state.0.lock().expect("simulation lock poisoned").map_view()
}

#[tauri::command]
fn get_lands(state: tauri::State<'_, GameState>) -> Vec<LandRowView> {
    state.0.lock().expect("simulation lock poisoned").land_rows()
}

#[tauri::command]
fn get_settlements(state: tauri::State<'_, GameState>) -> Vec<SettlementRowView> {
    state.0.lock().expect("simulation lock poisoned").settlement_rows()
}

/// Set how many days of its needs a settlement keeps in reserve, from 1 to `ReserveView.max_days`.
#[tauri::command]
fn set_reserve_days(state: tauri::State<'_, GameState>, settlement_id: String, days: u32) -> bool {
    state.0.lock().expect("simulation lock poisoned").set_reserve_days(&settlement_id, days)
}

/// Every trade agreement and every wagon.
#[tauri::command]
fn get_trade(state: tauri::State<'_, GameState>) -> TradeView {
    state.0.lock().expect("simulation lock poisoned").trade_view()
}

/// Agree that one settlement sends another `rate` of a resource a day, or change the rate of the agreement they
/// have for it (with `once`, send `rate` just once, as a shipment of its own); returns its id, or null if there are no
/// such settlements and resource.
#[tauri::command]
fn make_agreement(state: tauri::State<'_, GameState>, from_id: String, to_id: String, resource_id: String, rate: u32, once: bool) -> Option<String> {
    state.0.lock().expect("simulation lock poisoned").make_agreement(&from_id, &to_id, &resource_id, rate, once)
}

/// Agree that one settlement exports `rate` of a resource a day through the port of another (or its own), or change
/// the rate of the export it has for it (with `once`, export `rate` just once); returns its id, or null if there are no such settlements, resource and port.
#[tauri::command]
fn make_export(state: tauri::State<'_, GameState>, from_id: String, port_town_id: String, resource_id: String, rate: u32, once: bool) -> Option<String> {
    state.0.lock().expect("simulation lock poisoned").make_export(&from_id, &port_town_id, &resource_id, rate, once)
}

#[tauri::command]
fn set_agreement_rate(state: tauri::State<'_, GameState>, agreement_id: String, rate: u32) -> bool {
    state.0.lock().expect("simulation lock poisoned").set_agreement_rate(&agreement_id, rate)
}

#[tauri::command]
fn end_agreement(state: tauri::State<'_, GameState>, agreement_id: String) -> bool {
    state.0.lock().expect("simulation lock poisoned").end_agreement(&agreement_id)
}

/// How many entries of a land's action log the UI gets, newest first.
const ACTION_LOG_LIMIT: usize = 300;

#[tauri::command]
fn get_action_log(state: tauri::State<'_, GameState>, land_id: String) -> Vec<ActionLogEntryView> {
    state.0.lock().expect("simulation lock poisoned").action_log(&land_id, ACTION_LOG_LIMIT)
}

/// What each building of a settlement did over the last `days` days, at most a year.
#[tauri::command]
fn get_building_stats(state: tauri::State<'_, GameState>, settlement_id: String, days: u32) -> Vec<BuildingStatsView> {
    state.0.lock().expect("simulation lock poisoned").building_stats(&settlement_id, days)
}

/// The same for every settlement, by its id.
#[tauri::command]
fn get_all_building_stats(state: tauri::State<'_, GameState>, days: u32) -> BTreeMap<String, Vec<BuildingStatsView>> {
    state.0.lock().expect("simulation lock poisoned").all_building_stats(days)
}

#[tauri::command]
fn get_kingdoms(state: tauri::State<'_, GameState>) -> Vec<KingdomRowView> {
    state.0.lock().expect("simulation lock poisoned").kingdom_rows()
}

/// The state to start the game from: the files of the folder given by `--state <folder>`, read now, or
/// the embedded default one.
fn starting_state(mut args: impl Iterator<Item = String>) -> Result<StateFiles, String> {
    while let Some(arg) = args.next() {
        let folder = match arg.strip_prefix("--state") {
            Some("") => args.next().unwrap_or_default(),
            Some(rest) if rest.starts_with('=') => rest[1..].to_string(),
            _ => continue,
        };
        if folder.is_empty() {
            return Err("`--state` needs a folder, e.g. `--state assets/states/default`".into());
        }
        println!("Starting from the state in {folder}");
        return StateFiles::read(Path::new(&folder)).map_err(|e| e.to_string());
    }
    Ok(StateFiles {
        start: START_RON.into(),
        settlements: SETTLEMENTS_RON.into(),
        households: HOUSEHOLDS_RON.into(),
        kingdoms: KINGDOMS_RON.into(),
        roads: ROADS_RON.into(),
    })
}

/// Stop before the game opens: its data can't be used.
fn refuse(problem: impl std::fmt::Display) -> ! {
    eprintln!("{problem}");
    std::process::exit(1)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let state = starting_state(std::env::args().skip(1)).unwrap_or_else(|e| refuse(e));
    let data = DataDef::from_ron(DataSources {
        calendar: CALENDAR_RON,
        grounds: GROUNDS_RON,
        currencies: CURRENCIES_RON,
        resources: RESOURCES_RON,
        populations: POPULATIONS_RON,
        buildings: BUILDINGS_RON,
        map: MAP_RON,
        start: &state.start,
        settlements: &state.settlements,
        households: &state.households,
        kingdoms: &state.kingdoms,
        roads: &state.roads,
    })
    .unwrap_or_else(|e| refuse(e));
    let simulation = Arc::new(Mutex::new(Simulation::new(&data)));

    tauri::Builder::default()
        .manage(GameState(simulation.clone()))
        .setup(move |app| {
            let handle = app.handle().clone();
            thread::spawn(move || run_clock(simulation, handle));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_map,
            get_lands,
            get_settlements,
            set_reserve_days,
            get_trade,
            make_agreement,
            make_export,
            set_agreement_rate,
            end_agreement,
            get_kingdoms,
            get_action_log,
            get_building_stats,
            get_all_building_stats,
            get_clock,
            set_speed,
            toggle_pause
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
