use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use sim::{MigrationView, AgreementKindView, AgreementPlanView, AgreementView, ActionLogEntryView, BuildingStatsView, ClockView, DataDef, DataSources, KingdomRowView, LandRowView, MapView, SettlementRowView, Simulation, StateFiles, StockPlanView, TownStockView, TradeView};
use tauri::{AppHandle, Emitter};

const CALENDAR_RON: &str = include_str!("../../../assets/def/calendar.ron");
const GROUNDS_RON: &str = include_str!("../../../assets/def/grounds.ron");
const CURRENCIES_RON: &str = include_str!("../../../assets/def/currencies.ron");
const RESOURCES_RON: &str = include_str!("../../../assets/def/resources.ron");
const POPULATIONS_RON: &str = include_str!("../../../assets/def/populations.ron");
const BUILDINGS_RON: &str = include_str!("../../../assets/def/buildings.ron");
const MAP_RON: &str = include_str!("../../../assets/def/map.ron");
const START_RON: &str = include_str!("../../../assets/states/default/start.ron");
const SETTLEMENTS_RON: &str = include_str!("../../../assets/states/default/settlements.ron");
const HOUSEHOLDS_RON: &str = include_str!("../../../assets/states/default/households.ron");
const KINGDOMS_RON: &str = include_str!("../../../assets/states/default/kingdoms.ron");
const ROADS_RON: &str = include_str!("../../../assets/states/default/roads.ron");
const AGREEMENTS_RON: &str = include_str!("../../../assets/states/default/agreements.ron");

struct GameState(Arc<Mutex<Simulation>>);

const CLOCK_EVENT: &str = "clock";

const CLOCK_STEP: Duration = Duration::from_millis(10);

#[tauri::command]
fn get_clock(state: tauri::State<'_, GameState>) -> ClockView {
    state.0.lock().expect("simulation lock poisoned").clock_view()
}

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

fn run_clock(sim: Arc<Mutex<Simulation>>, app: AppHandle) {
    let mut last = Instant::now();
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

#[tauri::command]
fn get_trade(state: tauri::State<'_, GameState>, kingdom_id: String, days: u32) -> Option<TradeView> {
    state.0.lock().expect("simulation lock poisoned").trade_view(&kingdom_id, days)
}

#[tauri::command]
fn get_agreement(state: tauri::State<'_, GameState>, resource_id: String, kind: AgreementKindView, from_id: String, to_id: String) -> Option<AgreementView> {
    state.0.lock().expect("simulation lock poisoned").agreement(&resource_id, kind, &from_id, &to_id)
}

#[tauri::command]
fn set_agreement(state: tauri::State<'_, GameState>, plan: AgreementPlanView) -> bool {
    state.0.lock().expect("simulation lock poisoned").set_agreement(&plan)
}

#[tauri::command]
fn get_town_stocks(state: tauri::State<'_, GameState>, settlement_id: String, days: u32) -> Vec<TownStockView> {
    state.0.lock().expect("simulation lock poisoned").town_stocks(&settlement_id, days)
}

#[tauri::command]
fn set_town_stock(state: tauri::State<'_, GameState>, settlement_id: String, resource_id: String, plan: StockPlanView) -> bool {
    state.0.lock().expect("simulation lock poisoned").set_town_stock(&settlement_id, &resource_id, &plan)
}

#[tauri::command]
fn set_pact(state: tauri::State<'_, GameState>, kingdom_id: String, other_id: String, on: bool) -> bool {
    state.0.lock().expect("simulation lock poisoned").set_pact(&kingdom_id, &other_id, on)
}

const ACTION_LOG_LIMIT: usize = 300;

#[tauri::command]
fn get_action_log(state: tauri::State<'_, GameState>, land_id: String) -> Vec<ActionLogEntryView> {
    state.0.lock().expect("simulation lock poisoned").action_log(&land_id, ACTION_LOG_LIMIT)
}

#[tauri::command]
fn get_building_stats(state: tauri::State<'_, GameState>, settlement_id: String, days: u32) -> Vec<BuildingStatsView> {
    state.0.lock().expect("simulation lock poisoned").building_stats(&settlement_id, days)
}

#[tauri::command]
fn get_migration(state: tauri::State<'_, GameState>, settlement_id: String, days: u32) -> Option<MigrationView> {
    state.0.lock().expect("simulation lock poisoned").migration(&settlement_id, days)
}

#[tauri::command]
fn get_all_building_stats(state: tauri::State<'_, GameState>, days: u32) -> BTreeMap<String, Vec<BuildingStatsView>> {
    state.0.lock().expect("simulation lock poisoned").all_building_stats(days)
}

#[tauri::command]
fn get_kingdoms(state: tauri::State<'_, GameState>) -> Vec<KingdomRowView> {
    state.0.lock().expect("simulation lock poisoned").kingdom_rows()
}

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
        agreements: AGREEMENTS_RON.into(),
    })
}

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
        agreements: &state.agreements,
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
            get_trade,
            get_town_stocks,
            get_agreement,
            set_agreement,
            set_town_stock,
            set_pact,
            get_kingdoms,
            get_action_log,
            get_building_stats,
            get_all_building_stats,
            get_migration,
            get_clock,
            set_speed,
            toggle_pause
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
