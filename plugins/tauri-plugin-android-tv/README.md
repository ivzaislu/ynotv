# ynoTV Android TV platform bridge

Android-only Tauri plugin. Exposes environment inspection and native SurfaceView
preparation/release beneath the original WebView. Does not implement playback yet.
The existing Rust libmpv core remains the intended player.

See [port status, native dependency layout and limitations](../../docs/android-tv.md).

Commands: plugin:android-tv|environment, plugin:android-tv|prepare_surface
(geometry: x/y/width/height in physical WebView pixels), plugin:android-tv|release_surface.
Only the Android main-window capability grants access.
