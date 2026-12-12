package dev.ollo.app.bridge

import dev.ollo.app.generated.OlloDesignTokens
import java.util.logging.Level
import java.util.logging.Logger
import uniffi.ollo_ffi.FfiActiveTab
import uniffi.ollo_ffi.FfiCallState
import uniffi.ollo_ffi.FfiMediaCommand
import uniffi.ollo_ffi.FfiMediaInput
import uniffi.ollo_ffi.FfiMediaState
import uniffi.ollo_ffi.FfiLocale
import uniffi.ollo_ffi.FfiMascotActivity
import uniffi.ollo_ffi.FfiMascotIntent
import uniffi.ollo_ffi.FfiMascotMood
import uniffi.ollo_ffi.FfiPlacement
import uniffi.ollo_ffi.FfiShellMode
import uniffi.ollo_ffi.FfiSlotKind
import uniffi.ollo_ffi.OlloCoreHandle

data class OlloIslandUiState(
    val widthDp: Float = OlloDesignTokens.Geometry.COLLAPSED_WIDTH_DP,
    val heightDp: Float = OlloDesignTokens.Geometry.COLLAPSED_HEIGHT_DP,
    val cornerRadiusDp: Float = OlloDesignTokens.Geometry.PILL_CORNER_RADIUS_DP,
    val summaryText: String = "",
    val shellMode: FfiShellMode = FfiShellMode.COLLAPSED,
    val isAnimating: Boolean = false,
    val localeTag: String = "en-US",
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
    val pomodoroRemainingSecs: UInt = 0u,
    val pomodoroRunning: Boolean = false,
    val shelfCount: UInt = 0u,
    val mascot: FfiMascotIntent = FfiMascotIntent(
        FfiMascotMood.CALM, FfiMascotActivity.IDLE, 0f, 0f, 0f, 1f, null,
    ),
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
    fun petMascot(): OlloIslandUiState
    fun updateMedia(nowMs: Long, media: FfiMediaInput?): OlloIslandUiState
    fun requestMediaCommand(command: FfiMediaCommand): OlloIslandUiState
    fun takeMediaCommands(): List<FfiMediaCommand>
    fun updateCall(nowMs: Long, call: FfiCallState?): OlloIslandUiState
    fun toggleCallMute(): OlloIslandUiState
    fun updatePrivacy(nowMs: Long, micActive: Boolean, camActive: Boolean, appName: String?): OlloIslandUiState
    fun triggerVolumeHud(percent: Int, nowMs: Long): OlloIslandUiState
    fun triggerBatteryHud(percent: Int, nowMs: Long): OlloIslandUiState
    fun localize(key: String): String
    fun setLocale(localeTag: String): OlloIslandUiState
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

internal fun String.toFfiLocale(): FfiLocale =
    if (substringBefore('-').equals("id", ignoreCase = true)) FfiLocale.ID_ID else FfiLocale.EN_US

internal val FfiLocale.tag: String
    get() = when (this) {
        FfiLocale.EN_US -> "en-US"
        FfiLocale.ID_ID -> "id-ID"
    }

