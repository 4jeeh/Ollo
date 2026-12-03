package dev.ollo.app.overlay

import dev.ollo.app.bridge.OlloIslandUiState
import dev.ollo.app.generated.OlloDesignTokens
import kotlin.math.roundToInt

internal data class OverlayBoundsPx(val width: Int, val height: Int, val topMargin: Int)

internal fun overlayBoundsPx(state: OlloIslandUiState, density: Float): OverlayBoundsPx =
    OverlayBoundsPx(
        width = (state.widthDp * density).roundToInt(),
        height = (state.heightDp * density).roundToInt(),
        topMargin = (OlloDesignTokens.Geometry.TOP_MARGIN_FLOATING_DP * density).roundToInt(),
    )
