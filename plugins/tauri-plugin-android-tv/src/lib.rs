//! Android-only platform bridge. The shared Rust core continues to own libmpv.
use serde::{Deserialize, Serialize};
use tauri::{
    plugin::{Builder, PluginHandle, TauriPlugin},
    AppHandle, Manager, Runtime, State,
};

pub mod native_surface;
pub mod revocable;
pub mod surface_registry;
pub mod surface_slot;

pub struct AndroidTv<R: Runtime>(PluginHandle<R>);

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Environment {
    is_television: bool,
    sdk_int: u32,
    surface_ready: bool,
    playback_connected: bool,
}

/// Physical pixels relative to the Android WebView, not CSS pixels.
#[derive(Deserialize, Serialize)]
pub struct SurfaceGeometry {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

/// Reuse the original mpv_set_geometry physical-pixel contract, including 0x0 fullscreen.
pub fn set_geometry<R: Runtime>(
    app: &AppHandle<R>,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
) -> Result<(), String> {
    app.state::<AndroidTv<R>>()
        .0
        .run_mobile_plugin(
            "prepareSurface",
            SurfaceGeometry {
                x,
                y,
                width,
                height,
            },
        )
        .map_err(|e| e.to_string())
}

/// Keep an existing preview rectangle; create fullscreen only when no view exists.
pub fn ensure_surface<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    app.state::<AndroidTv<R>>()
        .0
        .run_mobile_plugin("ensureSurface", ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn environment<R: Runtime>(bridge: State<'_, AndroidTv<R>>) -> Result<Environment, String> {
    bridge
        .0
        .run_mobile_plugin("environment", ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn prepare_surface<R: Runtime>(
    bridge: State<'_, AndroidTv<R>>,
    geometry: SurfaceGeometry,
) -> Result<(), String> {
    bridge
        .0
        .run_mobile_plugin("prepareSurface", geometry)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn release_surface<R: Runtime>(bridge: State<'_, AndroidTv<R>>) -> Result<(), String> {
    bridge
        .0
        .run_mobile_plugin("releaseSurface", ())
        .map_err(|e| e.to_string())
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("android-tv")
        .invoke_handler(tauri::generate_handler![
            environment,
            prepare_surface,
            release_surface
        ])
        .setup(|app, api| {
            let handle = api.register_android_plugin("com.ynotv.androidtv", "AndroidTvPlugin")?;
            app.manage(AndroidTv(handle));
            Ok(())
        })
        .build()
}
