package dev.ollo.app

import dev.ollo.app.bridge.FallbackOlloCoreBridge
import dev.ollo.app.bridge.NativeOlloCoreBridge
import dev.ollo.app.bridge.OlloCoreBridge
import dev.ollo.app.bridge.OlloIslandUiState
import dev.ollo.app.bridge.createOlloCoreBridge
import dev.ollo.app.bridge.defaultFfiConfigState
import dev.ollo.app.bridge.toUiState
import dev.ollo.app.generated.OlloDesignTokens.Geometry
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.ollo_ffi.FfiActiveTab
import uniffi.ollo_ffi.FfiAssistantReply
import uniffi.ollo_ffi.FfiCallState
import uniffi.ollo_ffi.FfiClipboardEntry
import uniffi.ollo_ffi.FfiFeatureFlag
import uniffi.ollo_ffi.FfiLocale
import uniffi.ollo_ffi.FfiMascotActivity
import uniffi.ollo_ffi.FfiMascotIntent
import uniffi.ollo_ffi.FfiMascotMood
import uniffi.ollo_ffi.FfiMascotTintMode
import uniffi.ollo_ffi.FfiMediaState
import uniffi.ollo_ffi.FfiPetIntensity
import uniffi.ollo_ffi.FfiPlacement
import uniffi.ollo_ffi.FfiShelfEntry
import uniffi.ollo_ffi.FfiShellMode
import uniffi.ollo_ffi.FfiSlotKind
import uniffi.ollo_ffi.FfiSnapshot

internal fun withNativeCore(locale: String = "en-US", test: (OlloCoreBridge) -> Unit) {
    createOlloCoreBridge(locale).use { bridge ->
        assertTrue("Build host ollo_ffi with cargo build -p ollo-ffi", bridge is NativeOlloCoreBridge)
        test(bridge)
    }
}

class OlloCoreBridgeTest {
    private fun OlloCoreBridge.settle(startMs: Long): OlloIslandUiState {
        var frame = currentState()
        repeat(100) { step ->
            if (!frame.isAnimating) return frame
            frame = tick(16u, startMs + (step + 1) * 16L)
        }
        error("Geometry did not settle within 1600 ms")
    }

    @Test
    fun fallbackStaysIdleAndNeverWritesStorageOrCapturesClips() {
        FallbackOlloCoreBridge("id-ID", "saved").use { bridge ->
            val idle = bridge.currentState()
            assertEquals("id-ID", idle.localeTag)
            assertEquals("saved", idle.notesText)
            assertNull(idle.nextTickAtMs)
            assertEquals(idle, bridge.togglePomodoro())
            assertEquals(idle, bridge.pushClipboardEntry("secret", false, 1))
            assertEquals(idle, bridge.updateNotes("replacement"))
            assertFalse(bridge.takeNotesDirty())
            assertFalse(bridge.takeConfigDirty())
        }
    }

    @Test
    fun nativeCoreTogglesBetweenTokenSizes() {
        withNativeCore { bridge ->
            assertFalse(bridge.currentState().isExpanded)

            assertTrue(bridge.toggleExpanded().isExpanded)
            val expanded = bridge.settle(0)
            assertEquals(Geometry.EXPANDED_WIDTH_DP, expanded.widthDp, 0f)
            assertEquals(Geometry.EXPANDED_HEIGHT_DP, expanded.heightDp, 0f)

            assertFalse(bridge.toggleExpanded().isExpanded)
            val collapsed = bridge.settle(1600)
            assertEquals(Geometry.COLLAPSED_WIDTH_DP, collapsed.widthDp, 0f)
            assertEquals(Geometry.COLLAPSED_HEIGHT_DP, collapsed.heightDp, 0f)
        }
    }

    @Test
    fun nativeCoreClampsHudAndChangesLocale() {
        withNativeCore { bridge ->
            val hud = bridge.triggerVolumeHud(120, nowMs = 10)
            assertEquals("Volume 100%", hud.summaryText)
            assertEquals(100u.toUByte(), hud.hudPercent)
            val peek = bridge.settle(10)
            assertEquals(Geometry.PEEK_WIDTH_DP, peek.widthDp, 0f)
            assertEquals(Geometry.PEEK_HEIGHT_DP, peek.heightDp, 0f)
            assertEquals("Siap", bridge.setLocale("id-ID").let { bridge.localize("ollo-status-idle") })
        }
    }

    @Test
    fun batteryHudExpiresAtItsDeadlineAndPrivacyRemainsUntilCleared() {
        withNativeCore("id-ID") { bridge ->
            val battery = bridge.triggerBatteryHud(15, nowMs = 200)
            assertEquals("Baterai 15%", battery.summaryText)
            assertEquals("hud:battery", battery.activeSlotKey)
            assertEquals(2000L, battery.nextTickAtMs)
            assertEquals(FfiShellMode.PEEK, bridge.tick(0u, 1999).shellMode)

            val privacy = bridge.updatePrivacy(1999, micActive = true, camActive = true, appName = null)
            assertEquals(FfiSlotKind.PRIVACY_ALERT, privacy.slotKind)
            assertTrue(privacy.privacyMicActive && privacy.privacyCamActive)
            assertNull(privacy.hudPercent)
            assertNull(bridge.tick(0u, 2000).nextTickAtMs)
            assertEquals(FfiShellMode.COLLAPSED, bridge.updatePrivacy(2001, false, false, null).shellMode)
        }
    }

    @Test
    fun nativeActionsSelectTabsAndUpdateFocusShelfClipboardAndSettings() {
        withNativeCore("id-ID") { bridge ->
            val focus = bridge.selectTab(FfiActiveTab.FOCUS)
            assertTrue(focus.isExpanded)
            assertEquals(FfiActiveTab.FOCUS, focus.activeTab)
            assertEquals("Mulai Fokus", bridge.localize("ollo-action-focus-start"))
            assertTrue(bridge.togglePomodoro().pomodoroRunning)
            assertEquals(1499u, bridge.tick(1000u, 1000L).pomodoroRemainingSecs)
            assertEquals(1500u, bridge.resetPomodoro().pomodoroRemainingSecs)
            assertEquals(FfiMascotMood.PLAYFUL, bridge.petMascot().mascot.mood)

            val item = FfiShelfEntry("s1", "doc.pdf", "s1_doc.pdf", 2048uL, "application/pdf")
            assertEquals(1u, bridge.stageShelfItem(item).shelfCount)
            bridge.requestShelfExport("s1")
            assertEquals(listOf(item), bridge.takeShelfExports())
            bridge.removeShelfItem("s1")
            assertEquals(listOf(item), bridge.takeRemovedShelfItems())

            val clip = bridge.pushClipboardEntry("482910", sensitive = false, nowMs = 1100L)
            assertTrue(clip.clipboard.first().redacted)
            assertEquals("", clip.clipboard.first().preview)

            val updatedCfg = bridge.setFeatureFlag(FfiFeatureFlag.PRIVACY_REDACTION, true)
            assertTrue(updatedCfg.config.privacyRedaction)
            assertTrue(bridge.takeConfigDirty())

            val mono = bridge.setMascotTintMode(FfiMascotTintMode.MONOCHROME)
            assertEquals(FfiMascotTintMode.MONOCHROME, mono.config.mascotTintMode)
            assertTrue(mono.mascot.moodTintMonochrome)
            assertTrue(bridge.takeConfigDirty())
            assertTrue(bridge.exportConfigJson().contains("\"monochrome\""))

            val rubbed = bridge.petMascotWithIntensity(FfiPetIntensity.RUB, 1200L)
            assertEquals(FfiMascotMood.PLAYFUL, rubbed.mascot.mood)
            assertTrue(rubbed.mascot.petBoost > 0.5f)
            assertTrue(bridge.toggleAssistantInput(true).assistantInputOpen)
            val statusReply = bridge.queryAssistant("status", 1300L)
            assertFalse(statusReply.assistantInputOpen)
            assertTrue(statusReply.assistantReply?.summary?.isNotBlank() == true)
        }
    }

    @Test
    fun ffiSnapshotPassesThroughAnimatedDimensionsAndLocalizedSummary() {
        val cfg = defaultFfiConfigState(FfiLocale.ID_ID, FfiPlacement.FLOATING_CAPSULE)
        val shelfItem = FfiShelfEntry("s1", "notes.txt", "s1_notes.txt", 128uL, "text/plain")
        val clipItem = FfiClipboardEntry(1uL, "Hello", false, 500uL)
        val snapshot = FfiSnapshot(
            locale = FfiLocale.ID_ID,
            placement = FfiPlacement.FLOATING_CAPSULE,
            config = cfg,
            shellMode = FfiShellMode.EXPANDED,
            activeTab = FfiActiveTab.FOCUS,
            widthDp = 173.25f,
            heightDp = 54.5f,
            cornerRadiusDp = 21.5f,
            contentOpacity = 0.75f,
            isAnimating = true,
            nextExpiryMs = 1200uL,
            activeSlotKey = "hud:brightness",
            slotKind = FfiSlotKind.TRANSIENT_HUD,
            hudPercent = 62u,
            privacyMicActive = true,
            privacyCamActive = false,
            activeSummary = "Siap",
            media = FfiMediaState("Track", "Artist", "Album", "app", 1u, 20u, true, "Line", List(6) { 0.5f }),
            call = FfiCallState("Caller", 5u, true),
            mascot = FfiMascotIntent(
                mood = FfiMascotMood.CALM,
                activity = FfiMascotActivity.IDLE,
                gazeXNorm = 0f,
                gazeYNorm = 0f,
                bounceDp = 0f,
                scalePulse = 1f,
                blinkProgress = 0.2f,
                petBoost = 0f,
                nextWakeMs = 4200uL,
                moodTintMonochrome = false,
                focusStreak = 2u,
                speechText = null,
            ),
            assistantReply = FfiAssistantReply("24*7 = 168", null),
            assistantInputOpen = true,
            assistantInputText = "24*7",
            pomodoroRemainingSecs = 42u,
            pomodoroRunning = true,
            shelfCount = 1u,
            shelfItems = listOf(shelfItem),
            notesText = "Draft",
            clipboard = listOf(clipItem),
        )

        assertEquals(
            OlloIslandUiState(
                widthDp = 173.25f,
                heightDp = 54.5f,
                cornerRadiusDp = 21.5f,
                summaryText = "Siap",
                shellMode = FfiShellMode.EXPANDED,
                isAnimating = true,
                localeTag = "id-ID",
                config = cfg,
                contentOpacity = 0.75f,
                nextTickAtMs = 1200L,
                activeSlotKey = "hud:brightness",
                slotKind = FfiSlotKind.TRANSIENT_HUD,
                hudPercent = 62u,
                privacyMicActive = true,
                activeTab = FfiActiveTab.FOCUS,
                pomodoroRemainingSecs = 42u,
                pomodoroRunning = true,
                shelfCount = 1u,
                shelfItems = listOf(shelfItem),
                notesText = "Draft",
                clipboard = listOf(clipItem),
                mascot = snapshot.mascot,
                assistantReply = snapshot.assistantReply,
                assistantInputOpen = true,
                assistantInputText = "24*7",
                media = snapshot.media,
                call = snapshot.call,
            ),
            snapshot.toUiState(),
        )
        val peek = snapshot.copy(shellMode = FfiShellMode.PEEK, nextExpiryMs = null, privacyCamActive = true)
            .toUiState()
        assertFalse(peek.isExpanded)
        assertTrue(peek.privacyCamActive)
        assertNull(peek.nextTickAtMs)
    }
}
