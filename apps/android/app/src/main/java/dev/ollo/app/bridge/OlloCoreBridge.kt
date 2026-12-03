package dev.ollo.app.bridge

import dev.ollo.app.generated.OlloDesignTokens

/**
 * Snapshot state rendered by Compose UI.
 * In Phase 0 native UniFFI integration (`cargo ndk` + `uniffi-bindgen`),
 * [OlloCoreBridge] delegates directly to `uniffi.ollo_ffi.OlloCoreHandle`.
 */
data class OlloIslandUiState(
    val widthDp: Float = OlloDesignTokens.Geometry.COLLAPSED_WIDTH_DP,
    val heightDp: Float = OlloDesignTokens.Geometry.COLLAPSED_HEIGHT_DP,
    val cornerRadiusDp: Float = OlloDesignTokens.Geometry.PILL_CORNER_RADIUS_DP,
    val summaryText: String = "Ollo",
    val isExpanded: Boolean = false,
    val isAnimating: Boolean = false,
    val localeTag: String = "en-US",
)

interface OlloCoreBridge {
    fun currentState(): OlloIslandUiState
    fun toggleExpanded(): OlloIslandUiState
    fun triggerVolumeHud(percent: Int): OlloIslandUiState
    fun setLocale(localeTag: String): OlloIslandUiState
}

/**
 * Safe fallback bridge used until `libollo_ffi.so` is compiled for Android ABIs.
 */
class FallbackOlloCoreBridge : OlloCoreBridge {
    private var state = OlloIslandUiState()

    override fun currentState(): OlloIslandUiState = state

    override fun toggleExpanded(): OlloIslandUiState {
        val nextExpanded = !state.isExpanded
        state = state.copy(
            isExpanded = nextExpanded,
            widthDp = if (nextExpanded) {
                OlloDesignTokens.Geometry.EXPANDED_WIDTH_DP
            } else {
                OlloDesignTokens.Geometry.COLLAPSED_WIDTH_DP
            },
            heightDp = if (nextExpanded) {
                OlloDesignTokens.Geometry.EXPANDED_HEIGHT_DP
            } else {
                OlloDesignTokens.Geometry.COLLAPSED_HEIGHT_DP
            },
            cornerRadiusDp = if (nextExpanded) {
                OlloDesignTokens.Geometry.CARD_CORNER_RADIUS_DP
            } else {
                OlloDesignTokens.Geometry.PILL_CORNER_RADIUS_DP
            },
        )
        return state
    }

    override fun triggerVolumeHud(percent: Int): OlloIslandUiState {
        val clamped = percent.coerceIn(0, 100)
        state = state.copy(
            widthDp = OlloDesignTokens.Geometry.PEEK_WIDTH_DP,
            heightDp = OlloDesignTokens.Geometry.PEEK_HEIGHT_DP,
            summaryText = "Volume: $clamped%",
        )
        return state
    }

    override fun setLocale(localeTag: String): OlloIslandUiState {
        val summary = if (localeTag.startsWith("id")) "Siap" else "Ready"
        state = state.copy(localeTag = localeTag, summaryText = summary)
        return state
    }
}
