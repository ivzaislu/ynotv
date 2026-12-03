# ynoTV Android TV platform bridge

Android-only Tauri plugin. Exposes environment inspection and native SurfaceView
preparation/release beneath the original WebView. The main-player binding uses
the existing Rust libmpv core through AndroidMpv; actual playback is not validated yet.
Original geometry commands now use this bridge on Android, with 0x0 denoting fullscreen.
JNI retains the Java Surface through revocable GlobalRef leases. Surface callbacks
synchronously close the native consumer before revocation; resize updates are generation-scoped.
playbackConnected reports a native binding, not successful decoding or rendering.

See [port status, native dependency layout and limitations](../../docs/android-tv.md).

Commands: plugin:android-tv|environment, plugin:android-tv|prepare_surface
(geometry: x/y/width/height in physical WebView pixels), plugin:android-tv|release_surface.
Only the Android main-window capability grants access.

See [checks without APK](../../tools/README.md) for native type checks and library tests.
