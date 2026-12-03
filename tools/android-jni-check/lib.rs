//! Compile the production JNI bridge without the desktop bootstrap or a native player.
//! This verifies types only; it does not load a JVM, libmpv, or an Android app.
extern crate self as tauri_plugin_android_tv;

#[path = "../../packages/app/src-tauri/src/android_jni.rs"]
mod android_jni;
#[path = "../../plugins/tauri-plugin-android-tv/src/native_surface.rs"]
pub mod native_surface;
#[path = "../../plugins/tauri-plugin-android-tv/src/surface_slot.rs"]
pub mod surface_slot;
