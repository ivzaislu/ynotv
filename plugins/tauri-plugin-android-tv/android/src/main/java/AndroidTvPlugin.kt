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
    private val nativeSurface = NativeSurface()
    private var surfaceGeneration = 0L

    override fun load(webView: WebView) { this.webView = webView }

    @Command
    fun environment(invoke: Invoke) {
        activity.runOnUiThread {
            val result = JSObject()
            result.put("isTelevision", activity.packageManager.hasSystemFeature(PackageManager.FEATURE_LEANBACK))
            result.put("sdkInt", Build.VERSION.SDK_INT)
            result.put("surfaceReady", surfaceReady)
            // Reports an initialized native binding, not successful video decoding.
            result.put("playbackConnected", surfaceGeneration != 0L && nativeSurface.isPlaybackBound(surfaceGeneration))
            invoke.resolve(result)
        }
    }

    @Command
    fun prepareSurface(invoke: Invoke) {
        val geometry = invoke.parseArgs(SurfaceGeometry::class.java)
        activity.runOnUiThread { prepareSurfaceOnUiThread(invoke, geometry) }
    }

    @Command
    fun ensureSurface(invoke: Invoke) {
        activity.runOnUiThread {
            if (videoView != null) invoke.resolve()
            else prepareSurfaceOnUiThread(invoke, SurfaceGeometry())
        }
    }

    private fun prepareSurfaceOnUiThread(invoke: Invoke, geometry: SurfaceGeometry) {
        val web = webView
        val parent = web?.parent as? ViewGroup
        if (web == null || parent == null) {
            invoke.reject("Android WebView is not attached")
            return
        }
        val rect = try {
            resolveSurfaceRect(geometry.x, geometry.y, geometry.width, geometry.height, web.width, web.height)
        } catch (error: IllegalArgumentException) {
            invoke.reject(error.message)
            return
        }
        var video = videoView
        if (video == null) {
            originalBackground = web.background
            video = SurfaceView(activity)
            video.isFocusable = false
            video.isClickable = false
            video.holder.addCallback(this)
            // Below the existing WebView: original React overlays remain on top.
            parent.addView(video, parent.indexOfChild(web), ViewGroup.LayoutParams(rect.width, rect.height))
            videoView = video
            // Replace, rather than mutate, the original Drawable so release restores it.
            web.background = android.graphics.drawable.ColorDrawable(Color.TRANSPARENT)
        }
        video.layoutParams = video.layoutParams.apply {
            width = rect.width
            height = rect.height
        }
        video.x = web.x + rect.x
        video.y = web.y + rect.y
        // Acknowledges view creation, not Surface readiness or playback.
        invoke.resolve()
    }

    @Command
    fun releaseSurface(invoke: Invoke) {
        activity.runOnUiThread {
            releaseVideoView()
            invoke.resolve()
        }
    }

    private fun releaseVideoView() {
        detachNativeSurface()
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

    private fun detachNativeSurface() {
        if (surfaceGeneration != 0L) {
            nativeSurface.detach(surfaceGeneration)
            surfaceGeneration = 0L
        }
        surfaceReady = false
    }

    override fun surfaceCreated(holder: SurfaceHolder) {
        detachNativeSurface()
        if (holder.surface.isValid) {
            surfaceGeneration = nativeSurface.attach(holder.surface)
            surfaceReady = surfaceGeneration != 0L
        }
    }
    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        surfaceReady = surfaceGeneration != 0L && holder.surface.isValid
        if (surfaceReady && width > 0 && height > 0) nativeSurface.resize(surfaceGeneration, width, height)
    }
    override fun surfaceDestroyed(holder: SurfaceHolder) { detachNativeSurface() }
}
