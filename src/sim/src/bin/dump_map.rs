//! Prints the `MapView` the UI would get from `get_map`, as JSON on stdout.
//!
//! Used by the UI's browser-only dev mode (`make web`): the Vite dev server runs this on
//! every map request, so the browser sees the real sim output without building Tauri.
//!
//!     cargo run -q -p sim --bin dump_map [MAP_DIR]

use std::path::PathBuf;
use std::process::ExitCode;

use sim::{DataDef, Simulation};

fn main() -> ExitCode {
    let dir = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/map"));

    let map = match DataDef::load_dir(&dir) {
        Ok(map) => map,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let view = Simulation::new(&map).map_view();
    println!("{}", serde_json::to_string(&view).expect("MapView serializes"));
    ExitCode::SUCCESS
}
