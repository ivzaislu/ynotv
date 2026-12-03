package com.ynotv.androidtv

import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

class SurfaceRectTest {
    @Test fun fullscreenUsesWebViewExtentAndFollowsResize() {
        assertEquals(SurfaceRect(0, 0, 1920, 1080), resolveSurfaceRect(9, 8, 0, 0, 1920, 1080))
        assertEquals(SurfaceRect(0, 0, 1280, 720), resolveSurfaceRect(0, 0, 0, 0, 1280, 720))
    }

    @Test fun previewKeepsOriginalPhysicalCoordinates() {
        assertEquals(SurfaceRect(1200, 600, 720, 480), resolveSurfaceRect(1200, 600, 720, 480, 1920, 1080))
    }

    @Test fun rejectsPartialZeroSizeAndUnlaidOutWebView() {
        assertThrows(IllegalArgumentException::class.java) { resolveSurfaceRect(0, 0, 0, 720, 1920, 1080) }
        assertThrows(IllegalArgumentException::class.java) { resolveSurfaceRect(0, 0, 1280, 0, 1920, 1080) }
        assertThrows(IllegalArgumentException::class.java) { resolveSurfaceRect(0, 0, 0, 0, 0, 1080) }
    }

    @Test fun rejectsOutsideViewportAndIntegerOverflow() {
        assertThrows(IllegalArgumentException::class.java) { resolveSurfaceRect(-1, 0, 720, 480, 1920, 1080) }
        assertThrows(IllegalArgumentException::class.java) { resolveSurfaceRect(1201, 600, 720, 480, 1920, 1080) }
        assertThrows(IllegalArgumentException::class.java) { resolveSurfaceRect(Int.MAX_VALUE, 0, 20, 1, 1920, 1080) }
    }
}
