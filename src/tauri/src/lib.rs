use std::sync::Mutex;

use sim::{DataDef, DataSources, KingdomRowView, LandRowView, MapView, SettlementRowView, Simulation};

/// The map is embedded at compile time; edit `assets/map/*.ron` and rebuild.
const GROUNDS_RON: &str = include_str!("../../../assets/map/grounds.ron");
const RESOURCES_RON: &str = include_str!("../../../assets/map/resources.ron");
const BUILDINGS_RON: &str = include_str!("../../../assets/map/buildings.ron");
const MAP_RON: &str = include_str!("../../../assets/map/map.ron");
const SETTLEMENTS_RON: &str = include_str!("../../../assets/map/settlements.ron");
const KINGDOMS_RON: &str = include_str!("../../../assets/map/kingdoms.ron");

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

#[tauri::command]
fn get_kingdoms(state: tauri::State<'_, GameState>) -> Vec<KingdomRowView> {
    state.0.lock().expect("simulation lock poisoned").kingdom_rows()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let map = DataDef::from_ron(DataSources {
        grounds: GROUNDS_RON,
        resources: RESOURCES_RON,
        buildings: BUILDINGS_RON,
        map: MAP_RON,
        settlements: SETTLEMENTS_RON,
        kingdoms: KINGDOMS_RON,
    })
    .unwrap_or_else(|e| panic!("{e}"));
    let simulation = Simulation::new(&map);

    tauri::Builder::default()
        .manage(GameState(Mutex::new(simulation)))
        .invoke_handler(tauri::generate_handler![get_map, get_lands, get_settlements, get_kingdoms])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
