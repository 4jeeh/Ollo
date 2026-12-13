package dev.ollo.app

import android.view.WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN
import android.view.WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE
import android.view.WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL
import android.view.WindowManager.LayoutParams.FLAG_WATCH_OUTSIDE_TOUCH
import dev.ollo.app.bridge.NativeOlloCoreBridge
import dev.ollo.app.bridge.createOlloCoreBridgeFromStorage
import dev.ollo.app.generated.OlloDesignTokens.Colors
import dev.ollo.app.overlay.overlayWindowFlags
import dev.ollo.app.storage.OlloStorageRepository
import dev.ollo.app.ui.CompanionChip
import dev.ollo.app.ui.MascotPetGesture
import dev.ollo.app.ui.computeMascotWakeDelayMs
import dev.ollo.app.ui.mascotFaceColorArgb
import dev.ollo.app.ui.mascotStageHazeColorArgb
import dev.ollo.app.ui.sanitizeAssistantPrompt
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import uniffi.ollo_ffi.FfiActiveTab
import uniffi.ollo_ffi.FfiMascotMood
import uniffi.ollo_ffi.FfiMascotTintMode
import uniffi.ollo_ffi.FfiPetIntensity

class MascotCompanionTest {
    @get:Rule val temp = TemporaryFolder()

    @Test
    fun organicTintFollowsEveryMoodAndMonochromePreservesAlert() {
        val colors = mapOf(
            FfiMascotMood.CALM to Colors.MASCOT_TINT_CALM,
            FfiMascotMood.CURIOUS to Colors.MASCOT_TINT_CURIOUS,
            FfiMascotMood.FOCUSED to Colors.MASCOT_TINT_FOCUSED,
            FfiMascotMood.SLEEPY to Colors.MASCOT_TINT_SLEEPY,
            FfiMascotMood.PLAYFUL to Colors.MASCOT_TINT_PLAYFUL,
            FfiMascotMood.ALERT to Colors.MASCOT_TINT_ALERT,
            FfiMascotMood.PROUD to Colors.MASCOT_TINT_PROUD,
        )
        for ((mood, color) in colors) {
            assertEquals(color, mascotFaceColorArgb(mood, monochrome = false))
            assertEquals(
                if (mood == FfiMascotMood.ALERT) Colors.MASCOT_TINT_ALERT else Colors.TEXT_PRIMARY,
                mascotFaceColorArgb(mood, monochrome = true),
            )
            val hazeAlpha = (mascotStageHazeColorArgb(mood) ushr 24) / 255.0
            assertTrue(hazeAlpha > 0.0 && hazeAlpha <= 0.09)
        }
    }

    @Test
    fun onlyExpandedAskInputMakesTheOverlayFocusable() {
        val passive = FLAG_LAYOUT_IN_SCREEN or FLAG_NOT_FOCUSABLE
        val activeAsk = FLAG_LAYOUT_IN_SCREEN or FLAG_NOT_TOUCH_MODAL or FLAG_WATCH_OUTSIDE_TOUCH
        assertEquals(passive, overlayWindowFlags(isExpanded = false, assistantInputOpen = false))
        assertEquals(passive, overlayWindowFlags(isExpanded = false, assistantInputOpen = true))
        assertEquals(activeAsk, overlayWindowFlags(isExpanded = true, assistantInputOpen = true))
        assertEquals(passive, overlayWindowFlags(isExpanded = true, assistantInputOpen = false))
    }

    @Test
    fun wakesOnlyForCoreDeadlinesAndHandlesDueAndLargeDeadlines() {
        assertNull(computeMascotWakeDelayMs(null, 200L))
        assertEquals(100L, computeMascotWakeDelayMs(300uL, 200L))
        assertEquals(0L, computeMascotWakeDelayMs(200uL, 200L))
        assertEquals(0L, computeMascotWakeDelayMs(199uL, 200L))
        assertEquals(Long.MAX_VALUE - 1, computeMascotWakeDelayMs(ULong.MAX_VALUE, 200L))
    }

    @Test
    fun quickChipsStartFocusShowStatusAndOpenTheShelfThroughTheAssistant() {
        withNativeCore("id-ID") { bridge ->
            bridge.selectTab(FfiActiveTab.COMPANION)
            val focus = CompanionChip.FOCUS.dispatch(bridge, 1000L)
            assertTrue(focus.pomodoroRunning)
            assertEquals(1500u, focus.pomodoroRemainingSecs)
            assertEquals("Sesi fokus dimulai (25m).", focus.assistantReply?.summary)

            val status = CompanionChip.STATUS.dispatch(bridge, 1100L)
            assertEquals(FfiActiveTab.COMPANION, status.activeTab)
            assertTrue(status.pomodoroRunning)
            assertTrue(status.assistantReply?.summary.orEmpty().contains(bridge.localize("ollo-mascot-mood-focused")))

            val shelf = CompanionChip.SHELF.dispatch(bridge, 1200L)
            assertEquals(FfiActiveTab.SHELF, shelf.activeTab)
            assertEquals(bridge.localize("ollo-assistant-reply-shelf-empty"), shelf.assistantReply?.summary)
        }
    }

    @Test
    fun askOpensInputUntilSubmitTabChangeOrCollapse() {
        withNativeCore { bridge ->
            assertEquals("24*7 = 168", bridge.queryAssistant("24*7", 900L).assistantReply?.summary)
            assertTrue(CompanionChip.ASK.dispatch(bridge, 1000L).assistantInputOpen)
            assertFalse(bridge.queryAssistant("status", 1100L).assistantInputOpen)
            CompanionChip.ASK.dispatch(bridge, 1200L)
            assertFalse(bridge.selectTab(FfiActiveTab.FOCUS).assistantInputOpen)
            CompanionChip.ASK.dispatch(bridge, 1300L)
            assertFalse(bridge.toggleExpanded().assistantInputOpen)
        }
    }

    @Test
    fun threeQuickTapsUpgradeToARub() = withNativeCore { bridge ->
        val first = bridge.petMascotWithIntensity(FfiPetIntensity.TAP, 1000L)
        val second = bridge.petMascotWithIntensity(FfiPetIntensity.TAP, 1400L)
        val third = bridge.petMascotWithIntensity(FfiPetIntensity.TAP, 1900L)
        assertEquals(bridge.localize("ollo-mascot-pet-tap"), first.mascot.speechText)
        assertEquals(first.mascot.speechText, second.mascot.speechText)
        assertEquals(bridge.localize("ollo-mascot-pet-rub"), third.mascot.speechText)
        assertTrue(third.mascot.petBoost > second.mascot.petBoost)
    }

    @Test
    fun petGestureDispatchesATapOrOneCumulativeHorizontalRub() {
        withNativeCore { bridge ->
            val tap = MascotPetGesture(rubDistance = 24f, touchSlop = 8f, tapTimeoutMs = 100L)
            assertNull(tap.move(2f, 1f))
            val tapped = bridge.petMascotWithIntensity(requireNotNull(tap.release(90L)), 1000L)
            assertEquals(FfiMascotMood.PLAYFUL, tapped.mascot.mood)
            assertEquals(bridge.localize("ollo-mascot-pet-tap"), tapped.mascot.speechText)

            val rub = MascotPetGesture(rubDistance = 24f, touchSlop = 8f, tapTimeoutMs = 100L)
            assertNull(rub.move(12f, 0f))
            val rubbed = bridge.petMascotWithIntensity(requireNotNull(rub.move(-12f, 1f)), 2000L)
            assertEquals(bridge.localize("ollo-mascot-pet-rub"), rubbed.mascot.speechText)
            assertTrue(rubbed.mascot.petBoost > tapped.mascot.petBoost)
            assertNull(rub.move(24f, 0f))
            assertNull(rub.release(90L))

            val vertical = MascotPetGesture(rubDistance = 24f, touchSlop = 8f, tapTimeoutMs = 100L)
            assertNull(vertical.move(2f, 30f))
            assertNull(vertical.release(90L))
            val longPress = MascotPetGesture(rubDistance = 24f, touchSlop = 8f, tapTimeoutMs = 100L)
            assertNull(longPress.release(101L))
            assertEquals(FfiPetIntensity.TAP, longPress.release(100L))
        }
    }

    @Test
    fun promptKeepsCompleteUnicodeCodePointsWithinTheUtf8ByteLimit() {
        assertEquals("24 * 7", sanitizeAssistantPrompt("24\n*\t7\u0000"))
        assertEquals("a".repeat(124) + "🌿", sanitizeAssistantPrompt("a".repeat(124) + "🌿!"))
        assertEquals("a".repeat(125), sanitizeAssistantPrompt("a".repeat(125) + "🌿"))
        assertEquals("safe", sanitizeAssistantPrompt("safe\uD800"))
    }

    @Test
    fun tintPersistsInTheAtomicConfigFileAndCanBeChangedBack() {
        val repository = OlloStorageRepository(temp.root)
        withNativeCore { bridge ->
            assertTrue(bridge.setMascotTintMode(FfiMascotTintMode.MONOCHROME).mascot.moodTintMonochrome)
            assertTrue(bridge.takeConfigDirty())
            val monochrome = bridge.exportConfigJson()
            repository.saveConfig(monochrome)
            File(temp.root, "config.json.tmp").writeText("interrupted")
            assertEquals(monochrome, OlloStorageRepository(temp.root).loadConfig())
            createOlloCoreBridgeFromStorage(monochrome, "").use { restored ->
                assertTrue(restored is NativeOlloCoreBridge)
                assertEquals(FfiMascotTintMode.MONOCHROME, restored.currentState().config.mascotTintMode)
            }

            assertFalse(bridge.setMascotTintMode(FfiMascotTintMode.ORGANIC_MOOD).mascot.moodTintMonochrome)
            assertTrue(bridge.takeConfigDirty())
            val organic = bridge.exportConfigJson()
            repository.saveConfig(organic)
            assertNotEquals(monochrome, organic)
            assertEquals(organic, OlloStorageRepository(temp.root).loadConfig())
            assertTrue(organic.contains("\"organic_mood\""))
            assertFalse(File(temp.root, "config.json.tmp").exists())
        }
    }
}
