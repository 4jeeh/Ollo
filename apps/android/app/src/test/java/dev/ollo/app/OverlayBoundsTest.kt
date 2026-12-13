package dev.ollo.app

import dev.ollo.app.bridge.OlloIslandUiState
import dev.ollo.app.generated.OlloDesignTokens.Geometry
import dev.ollo.app.overlay.OverlayBoundsPx
import dev.ollo.app.overlay.CutoutInsetsPx
import dev.ollo.app.overlay.overlayBoundsPx
import org.junit.Assert.assertEquals
import org.junit.Test
import uniffi.ollo_ffi.FfiCallState
import uniffi.ollo_ffi.FfiPlacement
import uniffi.ollo_ffi.FfiShellMode

class OverlayBoundsTest {
    @Test
    fun compactWindowFitsBothTheExpandAndMuteTargets() {
        val compact = OlloIslandUiState(shellMode = FfiShellMode.COMPACT, heightDp = Geometry.COMPACT_HEIGHT_DP)
        val call = compact.copy(call = FfiCallState("Ada", 1u, false))
        assertEquals(Geometry.MIN_TOUCH_TARGET_DP.toInt(), overlayBoundsPx(call, 1f).height)
        assertEquals(Geometry.MIN_TOUCH_TARGET_DP.toInt(), overlayBoundsPx(compact, 1f).height)
    }

    @Test
    fun floatingMarginOffsetsTheWindowWithoutEnlargingTheTouchableArea() {
        val collapsed = OlloIslandUiState()
        val expanded = collapsed.copy(
            widthDp = Geometry.EXPANDED_WIDTH_DP,
            heightDp = Geometry.EXPANDED_HEIGHT_DP,
        )

        assertEquals(OverlayBoundsPx(331, 116, 21), overlayBoundsPx(collapsed, 2.625f))
        assertEquals(OverlayBoundsPx(1082, 515, 21), overlayBoundsPx(expanded, 2.625f))
    }

    @Test
    fun roundsIntermediateSnapshotDimensionsToPixels() {
        val frame = OlloIslandUiState(widthDp = 127.4f, heightDp = 45.2f)
        assertEquals(OverlayBoundsPx(334, 119, 21), overlayBoundsPx(frame, 2.625f))
    }

    @Test
    fun placesCapsuleBelowCenterPunchHoleAndTopNotch() {
        val collapsed = OlloIslandUiState()
        assertEquals(OverlayBoundsPx(126, 44, 36), overlayBoundsPx(collapsed, 1f, cutout = CutoutInsetsPx(top = 28)))
        assertEquals(OverlayBoundsPx(126, 44, 60), overlayBoundsPx(collapsed, 1f, cutout = CutoutInsetsPx(top = 52)))
    }

    @Test
    fun notchPlacementDoesNotAddTheFloatingGap() {
        val initial = OlloIslandUiState()
        val attached = initial.copy(config = initial.config.copy(placement = FfiPlacement.NOTCH_ATTACHED))
        assertEquals(52, overlayBoundsPx(attached, 2f, cutout = CutoutInsetsPx(top = 52)).topMargin)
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
