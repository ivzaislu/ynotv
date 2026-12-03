//! Compile production JNI and Android player ownership with the real libmpv2 API.
//! This verifies types only; it does not link/load native libmpv, a JVM or an Android app.
extern crate self as tauri_plugin_android_tv;
#[path = "../../packages/app/src-tauri/src/android_options.rs"]
pub mod android_options;

#[path = "../../packages/app/src-tauri/src/android_mpv.rs"]
pub mod android_mpv;
#[path = "../../plugins/tauri-plugin-android-tv/src/revocable.rs"]
pub mod revocable;
#[path = "../../plugins/tauri-plugin-android-tv/src/surface_registry.rs"]
pub mod surface_registry;

#[path = "../../packages/app/src-tauri/src/android_jni.rs"]
mod android_jni;
#[path = "../../plugins/tauri-plugin-android-tv/src/native_surface.rs"]
pub mod native_surface;
#[path = "../../plugins/tauri-plugin-android-tv/src/surface_slot.rs"]
pub mod surface_slot;
