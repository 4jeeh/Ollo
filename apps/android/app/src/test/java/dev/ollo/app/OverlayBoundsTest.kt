package dev.ollo.app

import dev.ollo.app.bridge.OlloIslandUiState
import dev.ollo.app.generated.OlloDesignTokens.Geometry
import dev.ollo.app.overlay.OverlayBoundsPx
import dev.ollo.app.overlay.CutoutInsetsPx
import dev.ollo.app.overlay.overlayBoundsPx
import org.junit.Assert.assertEquals
import org.junit.Test

class OverlayBoundsTest {
    @Test
    fun floatingMarginOffsetsTheWindowWithoutEnlargingTheTouchableArea() {
        val collapsed = OlloIslandUiState()
        val expanded = collapsed.copy(
            widthDp = Geometry.EXPANDED_WIDTH_DP,
            heightDp = Geometry.EXPANDED_HEIGHT_DP,
        )

        assertEquals(OverlayBoundsPx(331, 95, 21), overlayBoundsPx(collapsed, 2.625f))
        assertEquals(OverlayBoundsPx(1082, 515, 21), overlayBoundsPx(expanded, 2.625f))
    }

    @Test
    fun roundsIntermediateSnapshotDimensionsToPixels() {
        val frame = OlloIslandUiState(widthDp = 127.4f, heightDp = 37.2f)
        assertEquals(OverlayBoundsPx(334, 98, 21), overlayBoundsPx(frame, 2.625f))
    }

    @Test
    fun placesCapsuleBelowCenterPunchHoleAndTopNotch() {
        val collapsed = OlloIslandUiState()
        assertEquals(OverlayBoundsPx(126, 36, 36), overlayBoundsPx(collapsed, 1f, cutout = CutoutInsetsPx(top = 28)))
        assertEquals(OverlayBoundsPx(126, 36, 60), overlayBoundsPx(collapsed, 1f, cutout = CutoutInsetsPx(top = 52)))
    }

    @Test
    fun landscapeCutoutShiftsCenterAndClampsToSafeWidth() {
        val expanded = OlloIslandUiState(widthDp = Geometry.EXPANDED_WIDTH_DP, heightDp = Geometry.EXPANDED_HEIGHT_DP)
        assertEquals(
            OverlayBoundsPx(340, 196, 8, centerOffsetX = 20),
            overlayBoundsPx(expanded, 1f, displayWidth = 380, cutout = CutoutInsetsPx(left = 40)),
        )
        assertEquals(
            OverlayBoundsPx(340, 196, 8, centerOffsetX = -20),
            overlayBoundsPx(expanded, 1f, displayWidth = 380, cutout = CutoutInsetsPx(right = 40)),
        )
    }
}
