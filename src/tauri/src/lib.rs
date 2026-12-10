use std::sync::Mutex;

use sim::{DataDef, MapView, Simulation};

/// The map is embedded at compile time; edit `assets/map/*.ron` and rebuild.
const LANDS_RON: &str = include_str!("../../../assets/map/lands.ron");
const SETTLEMENTS_RON: &str = include_str!("../../../assets/map/settlements.ron");

struct GameState(Mutex<Simulation>);

#[tauri::command]
fn get_map(state: tauri::State<'_, GameState>) -> MapView {
    state.0.lock().expect("simulation lock poisoned").map_view()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let map = DataDef::from_ron(LANDS_RON, SETTLEMENTS_RON).unwrap_or_else(|e| panic!("{e}"));
    let simulation = Simulation::new(&map);

    tauri::Builder::default()
        .manage(GameState(Mutex::new(simulation)))
        .invoke_handler(tauri::generate_handler![get_map])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
