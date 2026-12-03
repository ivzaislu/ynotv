package com.ynotv.androidtv

import android.view.Surface

/** Native functions are exported by the existing Tauri application library.
 * The returned token is a generation number, never a native pointer.
 */
internal class NativeSurface {
    external fun attach(surface: Surface): Long
    external fun detach(generation: Long)
    external fun isPlaybackBound(generation: Long): Boolean
    external fun resize(generation: Long, width: Int, height: Int): Boolean
}
