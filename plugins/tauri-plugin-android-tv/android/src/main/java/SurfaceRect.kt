package com.ynotv.androidtv

internal data class SurfaceRect(val x: Int, val y: Int, val width: Int, val height: Int)

/** Matches the existing mpv_set_geometry contract in physical WebView pixels. */
internal fun resolveSurfaceRect(
    x: Int, y: Int, width: Int, height: Int, viewWidth: Int, viewHeight: Int
): SurfaceRect {
    require(viewWidth > 0 && viewHeight > 0) { "Android WebView is not laid out" }
    if (width == 0 && height == 0) return SurfaceRect(0, 0, viewWidth, viewHeight)
    require(x >= 0 && y >= 0 && width > 0 && height > 0 &&
        x.toLong() + width <= viewWidth.toLong() &&
        y.toLong() + height <= viewHeight.toLong()) {
        "Surface geometry must fit within the laid-out WebView (physical pixels)"
    }
    return SurfaceRect(x, y, width, height)
}
