package dev.ollo.app.overlay

import android.view.WindowInsets
import android.view.WindowMetrics
import dev.ollo.app.bridge.OlloIslandUiState
import dev.ollo.app.generated.OlloDesignTokens
import kotlin.math.roundToInt
import uniffi.ollo_ffi.FfiPlacement
import uniffi.ollo_ffi.FfiShellMode

internal data class OverlayBoundsPx(
    val width: Int,
    val height: Int,
    val topMargin: Int,
    val centerOffsetX: Int = 0,
)

internal data class CutoutInsetsPx(val left: Int = 0, val top: Int = 0, val right: Int = 0)

internal fun overlayBoundsPx(state: OlloIslandUiState, density: Float, metrics: WindowMetrics): OverlayBoundsPx {
    val cutout = metrics.windowInsets.displayCutout
    val insets = metrics.windowInsets.getInsetsIgnoringVisibility(WindowInsets.Type.displayCutout())
    return overlayBoundsPx(
        state,
        density,
        displayWidth = metrics.bounds.width(),
        cutout = CutoutInsetsPx(
            left = cutout?.safeInsetLeft ?: insets.left,
            top = cutout?.safeInsetTop ?: insets.top,
            right = cutout?.safeInsetRight ?: insets.right,
        ),
    )
}

internal fun overlayBoundsPx(
    state: OlloIslandUiState,
    density: Float,
    displayWidth: Int = Int.MAX_VALUE,
    cutout: CutoutInsetsPx = CutoutInsetsPx(),
): OverlayBoundsPx {
    val safeWidth = (displayWidth - cutout.left - cutout.right).coerceAtLeast(1)
    val hidden = state.shellMode == FfiShellMode.HIDDEN
    return OverlayBoundsPx(
        width = if (hidden) 1 else (state.widthDp * density).roundToInt().coerceIn(1, safeWidth),
        height = if (hidden) 1 else (state.touchHeightDp * density).roundToInt().coerceAtLeast(1),
        topMargin = cutout.top + if (state.config.placement == FfiPlacement.FLOATING_CAPSULE)
            (OlloDesignTokens.Geometry.TOP_MARGIN_FLOATING_DP * density).roundToInt() else 0,
        centerOffsetX = (cutout.left - cutout.right) / 2,
    )
}
