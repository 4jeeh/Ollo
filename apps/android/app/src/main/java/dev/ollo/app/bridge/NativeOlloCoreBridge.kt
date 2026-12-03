package dev.ollo.app.bridge

import dev.ollo.app.generated.OlloDesignTokens
import uniffi.ollo_ffi.FfiAction
import uniffi.ollo_ffi.FfiShellMode
import uniffi.ollo_ffi.FfiSnapshot
import uniffi.ollo_ffi.OlloCoreHandle

internal class NativeOlloCoreBridge(private val handle: OlloCoreHandle) : OlloCoreBridge {
    private var hudExpiresAtMs: Long? = null

    override fun currentState(): OlloIslandUiState = mapSnapshot(handle.snapshot())

    override fun toggleExpanded(): OlloIslandUiState = dispatch(FfiAction.ToggleExpanded)

    override fun triggerVolumeHud(percent: Int, nowMs: Long): OlloIslandUiState {
        val ttlMs = OlloDesignTokens.Motion.HUD_AUTO_DISMISS_MS
        hudExpiresAtMs = nowMs + ttlMs
        return dispatch(
            FfiAction.TriggerHud(
                key = "hud:volume",
                metric = "Volume",
                percent = percent.coerceIn(0, 100).toUByte(),
                nowMs = nowMs.toULong(),
                ttlMs = ttlMs.toULong(),
            ),
        )
    }

    override fun setLocale(localeTag: String): OlloIslandUiState =
        dispatch(FfiAction.SetLocale(localeTag.toFfiLocale()))

    override fun tick(dtMs: UInt, nowMs: Long): OlloIslandUiState {
        if (hudExpiresAtMs?.let { nowMs >= it } == true) hudExpiresAtMs = null
        return dispatch(FfiAction.Tick(dtMs, nowMs.toULong()))
    }

    override fun close() = handle.close()

    private fun dispatch(action: FfiAction): OlloIslandUiState = mapSnapshot(handle.dispatch(action))

    private fun mapSnapshot(snapshot: FfiSnapshot): OlloIslandUiState =
        snapshot.toUiState().copy(nextTickAtMs = hudExpiresAtMs)
}

internal fun FfiSnapshot.toUiState(): OlloIslandUiState = OlloIslandUiState(
    widthDp = widthDp,
    heightDp = heightDp,
    cornerRadiusDp = cornerRadiusDp,
    summaryText = activeSummary,
    isExpanded = shellMode == FfiShellMode.EXPANDED,
    isAnimating = isAnimating,
    localeTag = locale.tag,
)
