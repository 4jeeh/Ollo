package dev.ollo.app

import dev.ollo.app.bridge.FallbackOlloCoreBridge
import dev.ollo.app.bridge.OlloIslandUiState
import dev.ollo.app.bridge.createOlloCoreBridge
import dev.ollo.app.bridge.toUiState
import dev.ollo.app.generated.OlloDesignTokens.Geometry
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.ollo_ffi.FfiActiveTab
import uniffi.ollo_ffi.FfiLocale
import uniffi.ollo_ffi.FfiMascotActivity
import uniffi.ollo_ffi.FfiMascotIntent
import uniffi.ollo_ffi.FfiMascotMood
import uniffi.ollo_ffi.FfiPlacement
import uniffi.ollo_ffi.FfiShellMode
import uniffi.ollo_ffi.FfiSnapshot

class OlloCoreBridgeTest {
    @Test
    fun hostFallsBackAndTogglesBetweenTokenSizes() {
        createOlloCoreBridge().use { bridge ->
            assertTrue(bridge is FallbackOlloCoreBridge)
            assertFalse(bridge.currentState().isExpanded)

            val expanded = bridge.toggleExpanded()
            assertTrue(expanded.isExpanded)
            assertEquals(Geometry.EXPANDED_WIDTH_DP, expanded.widthDp, 0f)
            assertEquals(Geometry.EXPANDED_HEIGHT_DP, expanded.heightDp, 0f)

            val collapsed = bridge.toggleExpanded()
            assertFalse(collapsed.isExpanded)
            assertEquals(Geometry.COLLAPSED_WIDTH_DP, collapsed.widthDp, 0f)
            assertEquals(Geometry.COLLAPSED_HEIGHT_DP, collapsed.heightDp, 0f)
        }
    }

    @Test
    fun fallbackClampsHudAndChangesLocale() {
        createOlloCoreBridge().use { bridge ->
            val hud = bridge.triggerVolumeHud(120, nowMs = 10)
            assertEquals("Volume: 100%", hud.summaryText)
            assertEquals(Geometry.PEEK_WIDTH_DP, hud.widthDp, 0f)
            assertEquals(Geometry.PEEK_HEIGHT_DP, hud.heightDp, 0f)
            assertEquals("Siap", bridge.setLocale("id-ID").summaryText)
        }
    }

    @Test
    fun ffiSnapshotPassesThroughAnimatedDimensionsAndLocalizedSummary() {
        val snapshot = FfiSnapshot(
            locale = FfiLocale.ID_ID,
            placement = FfiPlacement.FLOATING_CAPSULE,
            shellMode = FfiShellMode.EXPANDED,
            activeTab = FfiActiveTab.MEDIA,
            widthDp = 173.25f,
            heightDp = 54.5f,
            cornerRadiusDp = 21.5f,
            contentOpacity = 1f,
            isAnimating = true,
            activeSlotKey = null,
            activeSummary = "Siap",
            mascot = FfiMascotIntent(FfiMascotMood.CALM, FfiMascotActivity.IDLE, 0f, 0f, 0f, 1f, null),
            pomodoroRemainingSecs = 0u,
            pomodoroRunning = false,
            shelfCount = 0u,
        )

        assertEquals(
            OlloIslandUiState(173.25f, 54.5f, 21.5f, "Siap", true, true, "id-ID"),
            snapshot.toUiState(),
        )
        assertFalse(snapshot.copy(shellMode = FfiShellMode.PEEK).toUiState().isExpanded)
    }
}
