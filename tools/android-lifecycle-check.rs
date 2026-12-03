//! Unit-test actual lifetime/synchronization code without loading JNI or libmpv.
#[path = "../packages/app/src-tauri/src/android_options.rs"]
mod android_options;
#[path = "../plugins/tauri-plugin-android-tv/src/revocable.rs"]
mod revocable;
#[path = "../plugins/tauri-plugin-android-tv/src/surface_registry.rs"]
mod surface_registry;
#[path = "../plugins/tauri-plugin-android-tv/src/surface_slot.rs"]
mod surface_slot;
