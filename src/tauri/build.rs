fn main() {
    println!("cargo:rerun-if-changed=../../assets/def");
    println!("cargo:rerun-if-changed=../../assets/states/default");
    tauri_build::build()
}
