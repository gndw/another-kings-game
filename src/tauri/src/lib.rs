use std::sync::Mutex;

use sim::{DataDef, LandRowView, MapView, SettlementRowView, Simulation};

/// The map is embedded at compile time; edit `assets/map/*.ron` and rebuild.
const TERRAINS_RON: &str = include_str!("../../../assets/map/terrains.ron");
const LANDS_RON: &str = include_str!("../../../assets/map/lands.ron");
const SETTLEMENTS_RON: &str = include_str!("../../../assets/map/settlements.ron");

struct GameState(Mutex<Simulation>);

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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let map = DataDef::from_ron(TERRAINS_RON, LANDS_RON, SETTLEMENTS_RON).unwrap_or_else(|e| panic!("{e}"));
    let simulation = Simulation::new(&map);

    tauri::Builder::default()
        .manage(GameState(Mutex::new(simulation)))
        .invoke_handler(tauri::generate_handler![get_map, get_lands, get_settlements])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
