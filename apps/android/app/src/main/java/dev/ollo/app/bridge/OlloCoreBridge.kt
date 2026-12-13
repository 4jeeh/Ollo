package dev.ollo.app.bridge

import dev.ollo.app.generated.OlloDesignTokens
import java.util.logging.Level
import java.util.logging.Logger
import uniffi.ollo_ffi.FfiActiveTab
import uniffi.ollo_ffi.FfiAssistantReply
import uniffi.ollo_ffi.FfiCallState
import uniffi.ollo_ffi.FfiClipboardEntry
import uniffi.ollo_ffi.FfiConfigState
import uniffi.ollo_ffi.FfiFeatureFlag
import uniffi.ollo_ffi.FfiLocale
import uniffi.ollo_ffi.FfiMascotActivity
import uniffi.ollo_ffi.FfiMascotIntent
import uniffi.ollo_ffi.FfiMascotMood
import uniffi.ollo_ffi.FfiMascotTintMode
import uniffi.ollo_ffi.FfiMediaCommand
import uniffi.ollo_ffi.FfiMediaInput
import uniffi.ollo_ffi.FfiMediaState
import uniffi.ollo_ffi.FfiPetIntensity
import uniffi.ollo_ffi.FfiPlacement
import uniffi.ollo_ffi.FfiShelfEntry
import uniffi.ollo_ffi.FfiShellMode
import uniffi.ollo_ffi.FfiSlotKind
import uniffi.ollo_ffi.OlloCoreHandle

fun defaultFfiConfigState(
    locale: FfiLocale = FfiLocale.EN_US,
    placement: FfiPlacement = FfiPlacement.FLOATING_CAPSULE,
): FfiConfigState = FfiConfigState(
    locale = locale,
    placement = placement,
    autoShrinkFullscreen = true,
    mascotTintMode = FfiMascotTintMode.ORGANIC_MOOD,
    mediaLyrics = true,
    audioVisualizer = true,
    transientHuds = true,
    smartNotifications = true,
    fileShelf = true,
    pomodoro = true,
    mascotCompanion = true,
    privacyRedaction = false,
)

data class OlloIslandUiState(
    val widthDp: Float = OlloDesignTokens.Geometry.COLLAPSED_WIDTH_DP,
    val heightDp: Float = OlloDesignTokens.Geometry.COLLAPSED_HEIGHT_DP,
    val cornerRadiusDp: Float = OlloDesignTokens.Geometry.PILL_CORNER_RADIUS_DP,
    val summaryText: String = "",
    val shellMode: FfiShellMode = FfiShellMode.COLLAPSED,
    val isAnimating: Boolean = false,
    val localeTag: String = "en-US",
    val config: FfiConfigState = defaultFfiConfigState(),
    val contentOpacity: Float = 1f,
    val nextTickAtMs: Long? = null,
    val activeSlotKey: String? = null,
    val slotKind: FfiSlotKind? = null,
    val hudPercent: UByte? = null,
    val privacyMicActive: Boolean = false,
    val privacyCamActive: Boolean = false,
    val activeTab: FfiActiveTab = FfiActiveTab.MEDIA,
    val media: FfiMediaState? = null,
    val call: FfiCallState? = null,
    val notificationAccessGranted: Boolean = true,
    val pomodoroRemainingSecs: UInt = 1500u,
    val pomodoroRunning: Boolean = false,
    val shelfCount: UInt = 0u,
    val shelfItems: List<FfiShelfEntry> = emptyList(),
    val notesText: String = "",
    val clipboard: List<FfiClipboardEntry> = emptyList(),
    val mascot: FfiMascotIntent = FfiMascotIntent(
        mood = FfiMascotMood.CALM,
        activity = FfiMascotActivity.IDLE,
        gazeXNorm = 0f,
        gazeYNorm = 0f,
        bounceDp = 0f,
        scalePulse = 1f,
        blinkProgress = 0f,
        petBoost = 0f,
        nextWakeMs = null,
        moodTintMonochrome = false,
        focusStreak = 0u,
        speechText = null,
    ),
    val assistantReply: FfiAssistantReply? = null,
    val assistantInputOpen: Boolean = false,
    val assistantInputText: String = "",
) {
    val isExpanded: Boolean get() = shellMode == FfiShellMode.EXPANDED
    val touchHeightDp: Float get() =
        if (shellMode == FfiShellMode.COMPACT && call != null)
            heightDp.coerceAtLeast(OlloDesignTokens.Geometry.MIN_TOUCH_TARGET_DP)
        else heightDp
}

interface OlloCoreBridge : AutoCloseable {
    fun currentState(): OlloIslandUiState
    fun toggleExpanded(): OlloIslandUiState
    fun selectTab(tab: FfiActiveTab): OlloIslandUiState
    fun togglePomodoro(): OlloIslandUiState
    fun resetPomodoro(): OlloIslandUiState
    fun petMascot(): OlloIslandUiState
    fun petMascotWithIntensity(intensity: FfiPetIntensity, nowMs: Long): OlloIslandUiState
    fun setPointerHover(hovered: Boolean, nowMs: Long): OlloIslandUiState
    fun setMascotGaze(xNorm: Float, yNorm: Float): OlloIslandUiState
    fun queryAssistant(prompt: String, nowMs: Long): OlloIslandUiState
    fun toggleAssistantInput(open: Boolean): OlloIslandUiState
    fun setMascotTintMode(mode: FfiMascotTintMode): OlloIslandUiState
    fun updateMedia(nowMs: Long, media: FfiMediaInput?): OlloIslandUiState
    fun requestMediaCommand(command: FfiMediaCommand): OlloIslandUiState
    fun takeMediaCommands(): List<FfiMediaCommand>
    fun updateCall(nowMs: Long, call: FfiCallState?): OlloIslandUiState
    fun toggleCallMute(): OlloIslandUiState
    fun updatePrivacy(nowMs: Long, micActive: Boolean, camActive: Boolean, appName: String?): OlloIslandUiState
    fun triggerVolumeHud(percent: Int, nowMs: Long): OlloIslandUiState
    fun triggerBatteryHud(percent: Int, nowMs: Long): OlloIslandUiState
    fun setDragHover(active: Boolean, fileCount: UInt, nowMs: Long): OlloIslandUiState
    fun stageShelfItem(entry: FfiShelfEntry): OlloIslandUiState
    fun removeShelfItem(id: String): OlloIslandUiState
    fun clearShelf(): OlloIslandUiState
    fun requestShelfExport(id: String): OlloIslandUiState
    fun takeShelfExports(): List<FfiShelfEntry>
    fun takeRemovedShelfItems(): List<FfiShelfEntry>
    fun updateNotes(text: String): OlloIslandUiState
    fun pushClipboardEntry(text: String, sensitive: Boolean, nowMs: Long): OlloIslandUiState
    fun copyClipboardEntry(id: ULong): OlloIslandUiState
    fun takeClipboardRequests(): List<String>
    fun clearClipboard(): OlloIslandUiState
    fun localize(key: String): String
    fun setLocale(localeTag: String): OlloIslandUiState
    fun setPlacement(placement: FfiPlacement, physicalNotchWidthDp: Float = 0f): OlloIslandUiState
    fun setAutoShrinkFullscreen(enabled: Boolean): OlloIslandUiState
    fun setFullscreenSuppressed(suppressed: Boolean): OlloIslandUiState
    fun setFeatureFlag(flag: FfiFeatureFlag, enabled: Boolean): OlloIslandUiState
    fun takeConfigDirty(): Boolean
    fun takeNotesDirty(): Boolean
    fun exportConfigJson(): String
    fun tick(dtMs: UInt, nowMs: Long): OlloIslandUiState
}

fun createOlloCoreBridge(localeTag: String = "en-US"): OlloCoreBridge {
    val locale = localeTag.toFfiLocale()
    return runCatching<OlloCoreBridge> {
        NativeOlloCoreBridge(OlloCoreHandle(locale, FfiPlacement.FLOATING_CAPSULE))
    }.getOrElse { failure ->
        if (failure !is Exception && failure !is LinkageError) throw failure
        Logger.getLogger("dev.ollo.app.bridge").log(Level.WARNING, "Ollo native core unavailable", failure)
        FallbackOlloCoreBridge(locale.tag)
    }
}

fun createOlloCoreBridgeFromStorage(
    configJson: String,
    initialNotes: String,
    fallbackLocaleTag: String = "en-US",
): OlloCoreBridge {
    val fallbackLocale = fallbackLocaleTag.toFfiLocale()
    return runCatching<OlloCoreBridge> {
        val json = configJson.ifBlank {
            """{"locale":"${fallbackLocale.tag.lowercase()}","placement":"floating_capsule"}"""
        }
        NativeOlloCoreBridge(OlloCoreHandle.newFromConfigJson(json, initialNotes))
    }.getOrElse { failure ->
        if (failure !is Exception && failure !is LinkageError) throw failure
        Logger.getLogger("dev.ollo.app.bridge").log(Level.WARNING, "Ollo native core unavailable", failure)
        FallbackOlloCoreBridge(fallbackLocale.tag, initialNotes, fallbackStoredConfig(configJson, fallbackLocale))
    }
}

internal fun String.toFfiLocale(): FfiLocale =
    if (substringBefore('-').equals("id", ignoreCase = true)) FfiLocale.ID_ID else FfiLocale.EN_US

internal val FfiLocale.tag: String
    get() = when (this) {
        FfiLocale.EN_US -> "en-US"
        FfiLocale.ID_ID -> "id-ID"
    }
