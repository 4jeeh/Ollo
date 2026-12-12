package dev.ollo.app.bridge

import dev.ollo.app.generated.OlloDesignTokens
import uniffi.ollo_ffi.FfiAction
import uniffi.ollo_ffi.FfiActiveTab
import uniffi.ollo_ffi.FfiCallState
import uniffi.ollo_ffi.FfiMediaCommand
import uniffi.ollo_ffi.FfiMediaInput
import uniffi.ollo_ffi.FfiSnapshot
import uniffi.ollo_ffi.OlloCoreHandle

internal class NativeOlloCoreBridge(private val handle: OlloCoreHandle) : OlloCoreBridge {
    override fun currentState(): OlloIslandUiState = handle.snapshot().toUiState()

    override fun toggleExpanded(): OlloIslandUiState = dispatch(FfiAction.ToggleExpanded)

    override fun selectTab(tab: FfiActiveTab): OlloIslandUiState = dispatch(FfiAction.SelectTab(tab))

    override fun togglePomodoro(): OlloIslandUiState = dispatch(FfiAction.TogglePomodoro)

    override fun petMascot(): OlloIslandUiState = dispatch(FfiAction.PetMascot)

    override fun updateMedia(nowMs: Long, media: FfiMediaInput?) =
        handle.updateMedia(nowMs.toULong(), media).toUiState()

    override fun requestMediaCommand(command: FfiMediaCommand) = handle.requestMediaCommand(command).toUiState()

    override fun takeMediaCommands() = handle.takeMediaCommands()

    override fun updateCall(nowMs: Long, call: FfiCallState?) = handle.updateCall(nowMs.toULong(), call).toUiState()

    override fun toggleCallMute() = handle.toggleCallMute().toUiState()

    override fun updatePrivacy(nowMs: Long, micActive: Boolean, camActive: Boolean, appName: String?) =
        handle.updatePrivacy(nowMs.toULong(), micActive, camActive, appName).toUiState()

    override fun triggerVolumeHud(percent: Int, nowMs: Long): OlloIslandUiState =
        triggerHud("volume", percent, nowMs)

    override fun triggerBatteryHud(percent: Int, nowMs: Long): OlloIslandUiState =
        triggerHud("battery", percent, nowMs)

    private fun triggerHud(metric: String, percent: Int, nowMs: Long): OlloIslandUiState =
        dispatch(
            FfiAction.TriggerHud(
                key = "hud:$metric",
                metric = metric,
                percent = percent.coerceIn(0, 100).toUByte(),
                nowMs = nowMs.toULong(),
                ttlMs = OlloDesignTokens.Motion.HUD_AUTO_DISMISS_MS.toULong(),
            ),
        )

    override fun localize(key: String): String = handle.localize(key)

    override fun setLocale(localeTag: String): OlloIslandUiState =
        dispatch(FfiAction.SetLocale(localeTag.toFfiLocale()))

    override fun tick(dtMs: UInt, nowMs: Long): OlloIslandUiState =
        dispatch(FfiAction.Tick(dtMs, nowMs.toULong()))

    override fun close() = handle.close()

    private fun dispatch(action: FfiAction): OlloIslandUiState = handle.dispatch(action).toUiState()
}

internal fun FfiSnapshot.toUiState(): OlloIslandUiState = OlloIslandUiState(
    widthDp = widthDp,
    heightDp = heightDp,
    cornerRadiusDp = cornerRadiusDp,
    summaryText = activeSummary,
    shellMode = shellMode,
    isAnimating = isAnimating,
    localeTag = locale.tag,
    contentOpacity = contentOpacity,
    nextTickAtMs = nextExpiryMs?.toLong(),
    activeSlotKey = activeSlotKey,
    slotKind = slotKind,
    hudPercent = hudPercent,
    privacyMicActive = privacyMicActive,
    privacyCamActive = privacyCamActive,
    activeTab = activeTab,
    media = media,
    call = call,
    pomodoroRemainingSecs = pomodoroRemainingSecs,
    pomodoroRunning = pomodoroRunning,
    shelfCount = shelfCount,
    mascot = mascot,
)
