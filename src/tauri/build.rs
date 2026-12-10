fn main() {
    // Rebuild when the hand-made map changes (it is embedded with include_str!).
    println!("cargo:rerun-if-changed=../../assets/map");
    tauri_build::build()
}
