use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use sim::{ActionLogEntryView, ClockView, DataDef, DataSources, KingdomRowView, LandRowView, MapView, SettlementRowView, Simulation};
use tauri::{AppHandle, Emitter};

/// The map is embedded at compile time; edit `assets/map/*.ron` and rebuild.
const CALENDAR_RON: &str = include_str!("../../../assets/map/calendar.ron");
const GROUNDS_RON: &str = include_str!("../../../assets/map/grounds.ron");
const RESOURCES_RON: &str = include_str!("../../../assets/map/resources.ron");
const POPULATIONS_RON: &str = include_str!("../../../assets/map/populations.ron");
const BUILDINGS_RON: &str = include_str!("../../../assets/map/buildings.ron");
const MAP_RON: &str = include_str!("../../../assets/map/map.ron");
const SETTLEMENTS_RON: &str = include_str!("../../../assets/map/settlements.ron");
const KINGDOMS_RON: &str = include_str!("../../../assets/map/kingdoms.ron");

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

/// How many entries of a land's action log the UI gets, newest first.
const ACTION_LOG_LIMIT: usize = 300;

#[tauri::command]
fn get_action_log(state: tauri::State<'_, GameState>, land_id: String) -> Vec<ActionLogEntryView> {
    state.0.lock().expect("simulation lock poisoned").action_log(&land_id, ACTION_LOG_LIMIT)
}

#[tauri::command]
fn get_kingdoms(state: tauri::State<'_, GameState>) -> Vec<KingdomRowView> {
    state.0.lock().expect("simulation lock poisoned").kingdom_rows()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let map = DataDef::from_ron(DataSources {
        calendar: CALENDAR_RON,
        grounds: GROUNDS_RON,
        resources: RESOURCES_RON,
        populations: POPULATIONS_RON,
        buildings: BUILDINGS_RON,
        map: MAP_RON,
        settlements: SETTLEMENTS_RON,
        kingdoms: KINGDOMS_RON,
    })
    .unwrap_or_else(|e| panic!("{e}"));
    let simulation = Arc::new(Mutex::new(Simulation::new(&map)));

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
            get_kingdoms,
            get_action_log,
            get_clock,
            set_speed,
            toggle_pause
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
