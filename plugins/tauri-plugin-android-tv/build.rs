fn main() {
    tauri_plugin::Builder::new(&["environment", "prepare_surface", "release_surface"])
        .android_path("android")
        .build();
}
