package com.ynotv.androidtv

import android.app.Activity
import android.content.pm.PackageManager
import android.graphics.Color
import android.os.Build
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.ViewGroup
import android.webkit.WebView
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg
class SurfaceGeometry {
    var x: Int = 0
    var y: Int = 0
    var width: Int = 0
    var height: Int = 0
}

/** Owns only the SurfaceView. Does not create a second player, WebView or UI. */
@TauriPlugin
class AndroidTvPlugin(private val activity: Activity) : Plugin(activity), SurfaceHolder.Callback {
    private var webView: WebView? = null
    private var videoView: SurfaceView? = null
    private var originalBackground: android.graphics.drawable.Drawable? = null
    private var surfaceReady = false

    override fun load(webView: WebView) { this.webView = webView }

    @Command
    fun environment(invoke: Invoke) {
        activity.runOnUiThread {
            val result = JSObject()
            result.put("isTelevision", activity.packageManager.hasSystemFeature(PackageManager.FEATURE_LEANBACK))
            result.put("sdkInt", Build.VERSION.SDK_INT)
            result.put("surfaceReady", surfaceReady)
            // False until ANativeWindow + shared libmpv integration is implemented.
            result.put("playbackConnected", false)
            invoke.resolve(result)
        }
    }

    @Command
    fun prepareSurface(invoke: Invoke) {
        val geometry = invoke.parseArgs(SurfaceGeometry::class.java)
        activity.runOnUiThread {
            val web = webView
            val parent = web?.parent as? ViewGroup
            if (web == null || parent == null) {
                invoke.reject("Android WebView is not attached")
                return@runOnUiThread
            }
            if (geometry.x < 0 || geometry.y < 0 || geometry.width <= 0 || geometry.height <= 0 ||
                geometry.x.toLong() + geometry.width > web.width.toLong() ||
                geometry.y.toLong() + geometry.height > web.height.toLong()) {
                invoke.reject("Surface geometry must fit within the laid-out WebView (physical pixels)")
                return@runOnUiThread
            }
            var video = videoView
            if (video == null) {
                originalBackground = web.background
                video = SurfaceView(activity)
                video.isFocusable = false
                video.isClickable = false
                video.holder.addCallback(this)
                // Below the existing WebView: original React overlays remain on top.
                parent.addView(video, parent.indexOfChild(web), ViewGroup.LayoutParams(geometry.width, geometry.height))
                videoView = video
                // Replace, rather than mutate, the original Drawable so release restores it.
                web.background = android.graphics.drawable.ColorDrawable(Color.TRANSPARENT)
            }
            video.layoutParams = video.layoutParams.apply {
                width = geometry.width
                height = geometry.height
            }
            video.x = web.x + geometry.x
            video.y = web.y + geometry.y
            // Acknowledges view creation, not Surface readiness or playback.
            invoke.resolve()
        }
    }

    @Command
    fun releaseSurface(invoke: Invoke) {
        activity.runOnUiThread {
            releaseVideoView()
            invoke.resolve()
        }
    }

    private fun releaseVideoView() {
        videoView?.let { video ->
            video.holder.removeCallback(this)
            (video.parent as? ViewGroup)?.removeView(video)
            webView?.background = originalBackground
        }
        videoView = null
        originalBackground = null
        surfaceReady = false
    }

    override fun onDestroy() {
        releaseVideoView()
        webView = null
    }

    override fun surfaceCreated(holder: SurfaceHolder) { surfaceReady = holder.surface.isValid }
    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        surfaceReady = holder.surface.isValid
    }
    override fun surfaceDestroyed(holder: SurfaceHolder) { surfaceReady = false }
}
