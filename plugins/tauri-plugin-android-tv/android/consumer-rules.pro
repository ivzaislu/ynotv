# JNI symbol names and Tauri/Jackson reflection are part of the bridge ABI.
-keep class com.ynotv.androidtv.NativeSurface { *; }
-keep class com.ynotv.androidtv.AndroidTvPlugin { *; }
-keep class com.ynotv.androidtv.SurfaceGeometry { *; }
