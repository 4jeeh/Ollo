package dev.ollo.app.bridge

import uniffi.ollo_ffi.FfiActiveTab
import uniffi.ollo_ffi.FfiCallState
import uniffi.ollo_ffi.FfiFeatureFlag
import uniffi.ollo_ffi.FfiMascotTintMode
import uniffi.ollo_ffi.FfiMediaCommand
import uniffi.ollo_ffi.FfiMediaInput
import uniffi.ollo_ffi.FfiPetIntensity
import uniffi.ollo_ffi.FfiPlacement
import uniffi.ollo_ffi.FfiShelfEntry

// Without Rust, stay idle and never overwrite persisted data with defaults.
internal class FallbackOlloCoreBridge(
    localeTag: String,
    initialNotes: String = "",
) : OlloCoreBridge {
    private val config = defaultFfiConfigState(localeTag.toFfiLocale()).copy(
        mediaLyrics = false,
        audioVisualizer = false,
        transientHuds = false,
        smartNotifications = false,
        fileShelf = false,
        pomodoro = false,
        mascotCompanion = false,
        privacyRedaction = true,
    )
    private val idle = OlloIslandUiState(
        localeTag = config.locale.tag,
        config = config,
        notesText = initialNotes,
    )

    override fun currentState() = idle
    override fun toggleExpanded() = idle
    override fun selectTab(tab: FfiActiveTab) = idle
    override fun togglePomodoro() = idle
    override fun resetPomodoro() = idle
    override fun petMascot() = idle
    override fun petMascotWithIntensity(intensity: FfiPetIntensity, nowMs: Long) = idle
    override fun setPointerHover(hovered: Boolean, nowMs: Long) = idle
    override fun setMascotGaze(xNorm: Float, yNorm: Float) = idle
    override fun queryAssistant(prompt: String, nowMs: Long) = idle
    override fun toggleAssistantInput(open: Boolean) = idle
    override fun setMascotTintMode(mode: FfiMascotTintMode) = idle
    override fun updateMedia(nowMs: Long, media: FfiMediaInput?) = idle
    override fun requestMediaCommand(command: FfiMediaCommand) = idle
    override fun takeMediaCommands() = emptyList<FfiMediaCommand>()
    override fun updateCall(nowMs: Long, call: FfiCallState?) = idle
    override fun toggleCallMute() = idle
    override fun updatePrivacy(nowMs: Long, micActive: Boolean, camActive: Boolean, appName: String?) = idle
    override fun triggerVolumeHud(percent: Int, nowMs: Long) = idle
    override fun triggerBatteryHud(percent: Int, nowMs: Long) = idle
    override fun setDragHover(active: Boolean, fileCount: UInt, nowMs: Long) = idle
    override fun stageShelfItem(entry: FfiShelfEntry) = idle
    override fun removeShelfItem(id: String) = idle
    override fun clearShelf() = idle
    override fun requestShelfExport(id: String) = idle
    override fun takeShelfExports() = emptyList<FfiShelfEntry>()
    override fun takeRemovedShelfItems() = emptyList<FfiShelfEntry>()
    override fun updateNotes(text: String) = idle
    override fun pushClipboardEntry(text: String, sensitive: Boolean, nowMs: Long) = idle
    override fun copyClipboardEntry(id: ULong) = idle
    override fun takeClipboardRequests() = emptyList<String>()
    override fun clearClipboard() = idle
    override fun localize(key: String) = key
    override fun setLocale(localeTag: String) = idle
    override fun setPlacement(placement: FfiPlacement, physicalNotchWidthDp: Float) = idle
    override fun setAutoShrinkFullscreen(enabled: Boolean) = idle
    override fun setFullscreenSuppressed(suppressed: Boolean) = idle
    override fun setFeatureFlag(flag: FfiFeatureFlag, enabled: Boolean) = idle
    override fun takeConfigDirty() = false
    override fun takeNotesDirty() = false
    override fun exportConfigJson() = "{}"
    override fun tick(dtMs: UInt, nowMs: Long) = idle
    override fun close() = Unit
}
