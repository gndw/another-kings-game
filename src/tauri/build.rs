fn main() {
    // Rebuild when the definitions or the default state change (they are embedded with include_str!).
    println!("cargo:rerun-if-changed=../../assets/def");
    println!("cargo:rerun-if-changed=../../assets/states/default");
    tauri_build::build()
}
