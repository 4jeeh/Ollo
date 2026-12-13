package dev.ollo.app.bridge

import dev.ollo.app.generated.OlloDesignTokens
import uniffi.ollo_ffi.FfiAction
import uniffi.ollo_ffi.FfiActiveTab
import uniffi.ollo_ffi.FfiCallState
import uniffi.ollo_ffi.FfiFeatureFlag
import uniffi.ollo_ffi.FfiMascotTintMode
import uniffi.ollo_ffi.FfiMediaCommand
import uniffi.ollo_ffi.FfiMediaInput
import uniffi.ollo_ffi.FfiPetIntensity
import uniffi.ollo_ffi.FfiPlacement
import uniffi.ollo_ffi.FfiShelfEntry
import uniffi.ollo_ffi.FfiSnapshot
import uniffi.ollo_ffi.OlloCoreHandle

internal class NativeOlloCoreBridge(private val handle: OlloCoreHandle) : OlloCoreBridge {
    override fun currentState(): OlloIslandUiState = handle.snapshot().toUiState()

    override fun toggleExpanded(): OlloIslandUiState = dispatch(FfiAction.ToggleExpanded)

    override fun selectTab(tab: FfiActiveTab): OlloIslandUiState = dispatch(FfiAction.SelectTab(tab))

    override fun togglePomodoro(): OlloIslandUiState = dispatch(FfiAction.TogglePomodoro)

    override fun resetPomodoro(): OlloIslandUiState = dispatch(FfiAction.ResetPomodoro)

    override fun petMascot(): OlloIslandUiState = dispatch(FfiAction.PetMascot)

    override fun petMascotWithIntensity(intensity: FfiPetIntensity, nowMs: Long): OlloIslandUiState =
        dispatch(FfiAction.PetMascotWithIntensity(intensity, nowMs.toULong()))

    override fun setPointerHover(hovered: Boolean, nowMs: Long): OlloIslandUiState =
        dispatch(FfiAction.SetPointerHover(hovered, nowMs.toULong()))

    override fun setMascotGaze(xNorm: Float, yNorm: Float): OlloIslandUiState =
        dispatch(FfiAction.SetMascotGaze(xNorm, yNorm))

    override fun queryAssistant(prompt: String, nowMs: Long): OlloIslandUiState =
        dispatch(FfiAction.QueryAssistant(prompt, nowMs.toULong()))

    override fun toggleAssistantInput(open: Boolean): OlloIslandUiState =
        dispatch(FfiAction.ToggleAssistantInput(open))

    override fun setMascotTintMode(mode: FfiMascotTintMode): OlloIslandUiState =
        dispatch(FfiAction.SetMascotTintMode(mode))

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

    override fun setDragHover(active: Boolean, fileCount: UInt, nowMs: Long): OlloIslandUiState =
        dispatch(FfiAction.SetDragHover(active, fileCount, nowMs.toULong()))

    override fun stageShelfItem(entry: FfiShelfEntry): OlloIslandUiState =
        dispatch(FfiAction.StageShelfItem(entry))

    override fun removeShelfItem(id: String): OlloIslandUiState =
        dispatch(FfiAction.RemoveShelfItem(id))

    override fun clearShelf(): OlloIslandUiState = dispatch(FfiAction.ClearShelf)

    override fun requestShelfExport(id: String): OlloIslandUiState =
        dispatch(FfiAction.RequestShelfExport(id))

    override fun takeShelfExports(): List<FfiShelfEntry> = handle.takeShelfExports()

    override fun takeRemovedShelfItems(): List<FfiShelfEntry> = handle.takeRemovedShelfItems()

    override fun updateNotes(text: String): OlloIslandUiState =
        dispatch(FfiAction.UpdateNotes(text))

    override fun pushClipboardEntry(text: String, sensitive: Boolean, nowMs: Long): OlloIslandUiState =
        dispatch(FfiAction.PushClipboardEntry(text, sensitive, nowMs.toULong()))

    override fun copyClipboardEntry(id: ULong): OlloIslandUiState =
        dispatch(FfiAction.CopyClipboardEntry(id))

    override fun takeClipboardRequests(): List<String> = handle.takeClipboardRequests()

    override fun clearClipboard(): OlloIslandUiState = dispatch(FfiAction.ClearClipboard)

    override fun localize(key: String): String = handle.localize(key)

    override fun setLocale(localeTag: String): OlloIslandUiState =
        dispatch(FfiAction.SetLocale(localeTag.toFfiLocale()))

    override fun setPlacement(placement: FfiPlacement, physicalNotchWidthDp: Float): OlloIslandUiState =
        dispatch(FfiAction.SetPlacement(placement, physicalNotchWidthDp))

    override fun setAutoShrinkFullscreen(enabled: Boolean): OlloIslandUiState =
        dispatch(FfiAction.SetAutoShrinkFullscreen(enabled))

    override fun setFullscreenSuppressed(suppressed: Boolean): OlloIslandUiState =
        dispatch(FfiAction.SetFullscreenSuppressed(suppressed))

    override fun setFeatureFlag(flag: FfiFeatureFlag, enabled: Boolean): OlloIslandUiState =
        dispatch(FfiAction.SetFeatureFlag(flag, enabled))

    override fun takeConfigDirty(): Boolean = handle.takeConfigDirty()

    override fun takeNotesDirty(): Boolean = handle.takeNotesDirty()

    override fun exportConfigJson(): String = handle.exportConfigJson()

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
    config = config,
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
    shelfItems = shelfItems,
    notesText = notesText,
    clipboard = clipboard,
    mascot = mascot,
    assistantReply = assistantReply,
    assistantInputOpen = assistantInputOpen,
    assistantInputText = assistantInputText,
)
